$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
$previous = @($env:CARGO_HOME, $env:RUSTUP_HOME, $env:PATH)
try {
    if (Test-Path -LiteralPath '.tools\cargo\bin\cargo.exe') {
        $env:CARGO_HOME = Join-Path $PSScriptRoot '.tools\cargo'
        $env:RUSTUP_HOME = Join-Path $PSScriptRoot '.tools\rustup'
        $env:PATH = "$env:CARGO_HOME\bin;$env:PATH"
    }
    cargo test --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Tests failed' }
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Build failed' }
    try {
        Copy-Item -LiteralPath 'target\release\territory.exe' -Destination 'Territory.exe' -Force
    } catch [System.IO.IOException] {
        if (($_.Exception.HResult -band 0xffff) -ne 32) { throw }
        Write-Output 'Territory.exe is in use. New build available in target\release\territory.exe'
    }
} finally {
    $env:CARGO_HOME, $env:RUSTUP_HOME, $env:PATH = $previous
    Pop-Location
}
