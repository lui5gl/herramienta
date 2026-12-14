use std::os::windows::io::AsRawHandle;
use std::process::Child;

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, TerminateJobObject,
};
use windows::core::PCWSTR;

const KILLED_EXIT_CODE: u32 = 1;

/// Job Object de Windows: agrupa el proceso y todo lo que lance para poder matarlos juntos.
pub struct Job(HANDLE);

// El handle de un Job Object es válido desde cualquier hilo.
unsafe impl Send for Job {}
unsafe impl Sync for Job {}

impl Job {
    pub fn for_process(child: &Child) -> Result<Self, String> {
        let handle = unsafe { CreateJobObjectW(None, PCWSTR::null()) }
            .map_err(|e| format!("No se pudo crear el grupo de procesos: {e}"))?;
        let job = Self(handle);
        unsafe { AssignProcessToJobObject(job.0, HANDLE(child.as_raw_handle())) }
            .map_err(|e| format!("No se pudo asociar el proceso a su grupo: {e}"))?;
        Ok(job)
    }

    pub fn terminate(&self) -> Result<(), String> {
        unsafe { TerminateJobObject(self.0, KILLED_EXIT_CODE) }
            .map_err(|e| format!("No se pudo detener el script: {e}"))
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}
