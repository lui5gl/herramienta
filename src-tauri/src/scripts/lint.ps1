param([Parameter(Mandatory = $true)] [string] $ScriptPath)

$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false

$tokens = $null
$errors = $null
[void][System.Management.Automation.Language.Parser]::ParseFile($ScriptPath, [ref]$tokens, [ref]$errors)
$diagnostics = @($errors | ForEach-Object {
        [pscustomobject]@{
            line     = $_.Extent.StartLineNumber
            column   = $_.Extent.StartColumnNumber
            severity = 'error'
            rule     = $_.ErrorId
            message  = $_.Message
        }
    })

# PSScriptAnalyzer es opcional; sin errores de sintaxis aporta reglas de estilo y buenas prácticas.
# Write-Host se excluye: la app lo usa para mostrar color en la salida y el aviso saltaría en cada línea.
$analyzerAvailable = [bool](Get-Module -ListAvailable -Name PSScriptAnalyzer)
if ($analyzerAvailable -and $errors.Count -eq 0) {
    $diagnostics += @(Invoke-ScriptAnalyzer -Path $ScriptPath -ExcludeRule PSAvoidUsingWriteHost | ForEach-Object {
            $severity = "$($_.Severity)".ToLowerInvariant()
            if ($severity -eq 'parseerror') { $severity = 'error' }
            [pscustomobject]@{
                line     = [int]$_.Line
                column   = [int]$_.Column
                severity = $severity
                rule     = $_.RuleName
                message  = $_.Message
            }
        })
}

$diagnostics = @($diagnostics | Sort-Object line, column)

[pscustomobject]@{ analyzerAvailable = $analyzerAvailable; diagnostics = $diagnostics } |
    ConvertTo-Json -Depth 4 -Compress
