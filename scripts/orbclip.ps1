# Orbclip - Windows dev/build launcher (PowerShell 5.1+)
#
# Why this exists:
#   1. Git Bash ships a GNU `link.exe` that shadows the MSVC linker, so cargo
#      fails with "link: extra operand". Always launch Tauri from PowerShell.
#   2. winget/rustup add ~/.cargo/bin to the USER path, but an already-running
#      session keeps the old PATH snapshot.
#   3. The VS installer crashes (exit 5002) when both `https_proxy` and
#      `HTTPS_PROXY` exist in the process environment (case-insensitive dict).
#   4. A non-interactive VS Build Tools install does not always register itself
#      with rustc. We resolve the MSVC / Windows SDK directories from the file
#      system instead of calling vcvars64.bat (which shells out to reg.exe and
#      is blocked by some security policies).
#
# Usage:
#   npm run win:dev
#   npm run win:build
#   npm run win:check

param(
    [ValidateSet('dev', 'build', 'check', 'compile', 'exe', 'test')]
    [string]$Mode = 'dev'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# Keep only the upper-case proxy variables. The VS Installer builds its child
# environment with a case-insensitive dictionary and throws on duplicates.
foreach ($n in @('http_proxy', 'https_proxy', 'all_proxy', 'no_proxy')) {
    [Environment]::SetEnvironmentVariable($n, $null, 'Process')
}

# Resolve MSVC toolchain + Windows SDK paths without spawning any helper exe.
$vsRoot = 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools'
$msvcRoot = Join-Path $vsRoot 'VC\Tools\MSVC'
$sdkRoot = 'C:\Program Files (x86)\Windows Kits\10'

if (Test-Path $msvcRoot) {
    $msvc = Get-ChildItem $msvcRoot -Directory -ErrorAction SilentlyContinue |
            Sort-Object Name -Descending | Select-Object -First 1
    if ($msvc) {
        $env:PATH = "$(Join-Path $msvc.FullName 'bin\Hostx64\x64');$env:PATH"
        $env:LIB = "$(Join-Path $msvc.FullName 'lib\x64');$env:LIB"
        $env:INCLUDE = "$(Join-Path $msvc.FullName 'include');$env:INCLUDE"
        Write-Host "MSVC $($msvc.Name) resolved" -ForegroundColor DarkGray
    }
}

if (Test-Path (Join-Path $sdkRoot 'Lib')) {
    $sdk = Get-ChildItem (Join-Path $sdkRoot 'Lib') -Directory -ErrorAction SilentlyContinue |
           Sort-Object Name -Descending | Select-Object -First 1
    if ($sdk) {
        $v = $sdk.Name
        $lib = Join-Path $sdkRoot "Lib\$v"
        $inc = Join-Path $sdkRoot "Include\$v"
        $env:LIB = "$(Join-Path $lib 'um\x64');$(Join-Path $lib 'ucrt\x64');$env:LIB"
        $env:INCLUDE = "$(Join-Path $inc 'um');$(Join-Path $inc 'ucrt');$(Join-Path $inc 'shared');$(Join-Path $inc 'winrt');$env:INCLUDE"
        $env:PATH = "$(Join-Path $sdkRoot "bin\$v\x64");$env:PATH"
        Write-Host "Windows SDK $v resolved" -ForegroundColor DarkGray
    }
}

$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (Test-Path $cargoBin) {
    $already = $env:PATH -split ';' | Where-Object { $_ -ieq $cargoBin }
    if (-not $already) { $env:PATH = "$cargoBin;$env:PATH" }
}

$rustc = Join-Path $cargoBin 'rustc.exe'
if (-not (Test-Path $rustc)) { throw "rustc not found at $rustc" }
Write-Host "Orbclip $Mode | $(& $rustc --version)" -ForegroundColor Cyan

switch ($Mode) {
    'dev'   { npm run tauri dev }
    'build' { npm run tauri build }
    'exe'   {
        # Release build WITHOUT the MSI/NSIS bundler: embeds the frontend assets
        # and produces a standalone target/release/orbclip.exe that can be
        # double-clicked without a running Vite dev server.
        #
        # NOTE: invoke cargo DIRECTLY. Routing through `npm -> tauri CLI (node)
        # -> cargo` adds a piped stdio layer that deadlocked rustc on this
        # machine (reproducible on quote v1.0.47, CPU ~0.8s over 7 minutes).
        npm run build
        if ($LASTEXITCODE -ne 0) { throw "frontend build failed" }
        & (Join-Path $cargoBin 'cargo.exe') build `
            --manifest-path (Join-Path $root 'src-tauri\Cargo.toml') `
            --bins --features tauri/custom-protocol --release
    }
    'compile' {
        & (Join-Path $cargoBin 'cargo.exe') build --manifest-path (Join-Path $root 'src-tauri\Cargo.toml')
    }
    'test' {
        # Runs the Rust unit tests (settings validation, legacy settings.json
        # migration, hotkey mapping). No engine, no model, no real capture.
        & (Join-Path $cargoBin 'cargo.exe') test --manifest-path (Join-Path $root 'src-tauri\Cargo.toml') -- --nocapture
    }
    'check' {
        # Fail fast: a later successful step must not mask an earlier failure.
        npm run build
        if ($LASTEXITCODE -ne 0) { throw "vite build failed with exit code $LASTEXITCODE" }
        npm run check
        if ($LASTEXITCODE -ne 0) { throw "svelte-check failed with exit code $LASTEXITCODE" }
        & (Join-Path $cargoBin 'cargo.exe') check --manifest-path (Join-Path $root 'src-tauri\Cargo.toml')
    }
}

if ($LASTEXITCODE -ne 0) { throw "Command failed with exit code $LASTEXITCODE" }
