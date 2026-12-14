use std::fs;
use std::io::{self, BufRead, BufReader, Read};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::model::{LintReport, OutputLine, OutputStream, ScriptLanguage};

// Windows PowerShell 5.1: viene con todas las versiones de Windows soportadas.
const POWERSHELL_EXE: &str = "powershell.exe";
/// Intérpretes de Python por orden de preferencia: el lanzador `py` elige la versión 3 más reciente.
const PYTHON_CANDIDATES: [(&str, &[&str]); 2] = [("py", &["-3"]), ("python", &[])];
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
// Sin BOM, PowerShell 5.1 lee el .ps1 como ANSI y rompe tildes y eñes.
const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";
const POWERSHELL_HOST: (&str, &str) = ("host.ps1", include_str!("host.ps1"));
const POWERSHELL_LINT: (&str, &str) = ("lint.ps1", include_str!("lint.ps1"));
const PYTHON_LINT: (&str, &str) = ("lint.py", include_str!("lint.py"));
/// Agrupa la salida en lotes para no saturar la vista con un evento por línea.
const FLUSH_INTERVAL: Duration = Duration::from_millis(50);
const MAX_BATCH_LINES: usize = 500;
/// Una línea sin salto más larga se corta para no acumular memoria sin límite.
const MAX_LINE_BYTES: u64 = 64 * 1024;

/// Script temporal que se borra al soltarse.
pub struct TempScript(PathBuf);

impl Drop for TempScript {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Lanza los intérpretes con los scripts auxiliares instalados en su carpeta.
#[derive(Clone)]
pub struct Runner {
    dir: PathBuf,
}

impl Runner {
    pub fn install(dir: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(&dir).map_err(|e| format!("No se pudo crear {}: {e}", dir.display()))?;
        for (name, content) in [POWERSHELL_HOST, POWERSHELL_LINT] {
            write_source(&dir.join(name), content, true)?;
        }
        write_source(&dir.join(PYTHON_LINT.0), PYTHON_LINT.1, false)?;
        Ok(Self { dir })
    }

    /**
     * Lanzar script
     *
     * Vuelca el código a un temporal y lo ejecuta sin ventana ni entrada
     * interactiva, con stdout y stderr canalizados. No espera a que termine.
     *
     * [Entrada]: Directorio de trabajo, id (para el nombre del temporal), lenguaje y código.
     * [Salida]: Proceso en marcha y su temporal, que debe vivir hasta que termine.
     */
    pub fn spawn(
        &self,
        working_dir: &Path,
        script_id: u64,
        language: ScriptLanguage,
        content: &str,
    ) -> Result<(Child, TempScript), String> {
        let temp = self.write_temp(&format!("script-{script_id}"), language, content)?;
        let child = match language {
            ScriptLanguage::Powershell => self
                .powershell(POWERSHELL_HOST.0, &temp.0)
                .current_dir(working_dir)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| format!("No se pudo iniciar {POWERSHELL_EXE}: {e}")),
            ScriptLanguage::Python => with_python(|mut command| {
                // -u: sin búfer, para ver la salida en vivo.
                command
                    .arg("-u")
                    .arg(&temp.0)
                    .current_dir(working_dir)
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
            }),
        }?;
        Ok((child, temp))
    }

    /**
     * Revisar script
     *
     * Analiza la sintaxis con el parser del propio lenguaje y, si está
     * instalado, aplica el analizador opcional (PSScriptAnalyzer o pyflakes).
     * No ejecuta el código.
     *
     * [Entrada]: Lenguaje y código a revisar (puede no estar guardado).
     * [Salida]: Diagnósticos; error si el intérprete falla o responde algo inesperado.
     */
    pub fn lint(&self, language: ScriptLanguage, content: &str) -> Result<LintReport, String> {
        let temp = self.write_temp("lint", language, content)?;
        let output: Output = match language {
            ScriptLanguage::Powershell => self
                .powershell(POWERSHELL_LINT.0, &temp.0)
                .output()
                .map_err(|e| format!("No se pudo iniciar {POWERSHELL_EXE}: {e}")),
            ScriptLanguage::Python => {
                with_python(|mut command| command.arg(self.dir.join(PYTHON_LINT.0)).arg(&temp.0).output())
            }
        }?;
        if !output.status.success() {
            return Err(format!(
                "El linter falló: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        serde_json::from_slice(&output.stdout)
            .map_err(|e| format!("Respuesta del linter inválida: {e}"))
    }

    // ExecutionPolicy Bypass solo afecta a este proceso: el usuario lanza explícitamente su propio script.
    fn powershell(&self, helper: &str, script: &Path) -> Command {
        let mut command = Command::new(POWERSHELL_EXE);
        command
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(self.dir.join(helper))
            .arg("-ScriptPath")
            .arg(script)
            .stdin(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW);
        command
    }

    fn write_temp(
        &self,
        prefix: &str,
        language: ScriptLanguage,
        content: &str,
    ) -> Result<TempScript, String> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = self
            .dir
            .join(format!("{prefix}-{stamp}.{}", language.extension()));
        write_source(&path, content, language == ScriptLanguage::Powershell)?;
        Ok(TempScript(path))
    }
}

/// Ejecuta `run` con el primer intérprete de Python disponible, ya configurado para UTF-8 sin ventana.
fn with_python<T>(run: impl Fn(Command) -> io::Result<T>) -> Result<T, String> {
    for (exe, args) in PYTHON_CANDIDATES {
        let mut command = Command::new(exe);
        command
            .args(args)
            .env("PYTHONIOENCODING", "utf-8")
            .env("PYTHONUTF8", "1")
            // Con la salida canalizada muchas librerías desactivan el color; la vista sí lo muestra.
            .env("FORCE_COLOR", "1")
            .stdin(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW);
        match run(command) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            result => return result.map_err(|e| format!("No se pudo iniciar {exe}: {e}")),
        }
    }
    Err("No se encontró Python (py ni python). Instálalo desde python.org".into())
}

/**
 * Canalizar salida
 *
 * Lee stdout y stderr en paralelo y entrega sus líneas por lotes, en el orden
 * en que llegan.
 *
 * [Entrada]: Proceso con salidas canalizadas y receptor de cada lote.
 * [Salida]: Hilo que termina cuando ambos flujos se cierran.
 */
pub fn pump_output(
    child: &mut Child,
    emit: impl Fn(Vec<OutputLine>) + Send + 'static,
) -> JoinHandle<()> {
    let (tx, rx) = mpsc::channel();
    if let Some(stdout) = child.stdout.take() {
        spawn_reader(stdout, OutputStream::Stdout, tx.clone());
    }
    if let Some(stderr) = child.stderr.take() {
        spawn_reader(stderr, OutputStream::Stderr, tx.clone());
    }
    drop(tx);
    thread::spawn(move || batch_lines(&rx, emit))
}

fn spawn_reader<R: Read + Send + 'static>(source: R, stream: OutputStream, tx: Sender<OutputLine>) {
    thread::spawn(move || {
        let mut reader = BufReader::new(source);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match reader.by_ref().take(MAX_LINE_BYTES).read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let text = String::from_utf8_lossy(&buf)
                        .trim_end_matches(['\r', '\n'])
                        .to_owned();
                    if tx.send(OutputLine { stream, text }).is_err() {
                        break;
                    }
                }
            }
        }
    });
}

fn batch_lines(rx: &Receiver<OutputLine>, emit: impl Fn(Vec<OutputLine>)) {
    while let Ok(first) = rx.recv() {
        let started = Instant::now();
        let mut batch = vec![first];
        while batch.len() < MAX_BATCH_LINES {
            match rx.recv_timeout(FLUSH_INTERVAL.saturating_sub(started.elapsed())) {
                Ok(line) => batch.push(line),
                Err(_) => break,
            }
        }
        emit(batch);
    }
}

fn write_source(path: &Path, content: &str, with_bom: bool) -> Result<(), String> {
    let mut bytes = if with_bom { UTF8_BOM.to_vec() } else { Vec::new() };
    bytes.extend_from_slice(content.as_bytes());
    fs::write(path, bytes).map_err(|e| format!("No se pudo escribir {}: {e}", path.display()))
}
