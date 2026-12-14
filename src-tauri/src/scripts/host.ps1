param([Parameter(Mandatory = $true)] [string] $ScriptPath)

[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false

# Con la salida redirigida Write-Host pierde los colores: se convierten a secuencias ANSI.
function Write-Host {
    param(
        [Parameter(Position = 0, ValueFromPipeline = $true, ValueFromRemainingArguments = $true)] $Object,
        [switch] $NoNewline,
        $Separator = ' ',
        [Nullable[ConsoleColor]] $ForegroundColor,
        [Nullable[ConsoleColor]] $BackgroundColor
    )
    process {
        $text = @($Object | ForEach-Object { "$_" }) -join $Separator
        # Índice = valor de ConsoleColor; valor = color de primer plano ANSI.
        $ansi = 30, 34, 32, 36, 31, 35, 33, 37, 90, 94, 92, 96, 91, 95, 93, 97
        $codes = @()
        if ($null -ne $ForegroundColor) { $codes += $ansi[[int]$ForegroundColor] }
        if ($null -ne $BackgroundColor) { $codes += $ansi[[int]$BackgroundColor] + 10 }
        if ($codes.Count -gt 0) {
            $text = [char]27 + '[' + ($codes -join ';') + 'm' + $text + [char]27 + '[0m'
        }
        Microsoft.PowerShell.Utility\Write-Host -Object $text -NoNewline:$NoNewline
    }
}

& $ScriptPath
exit $LASTEXITCODE
