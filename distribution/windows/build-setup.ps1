param(
    [string]$Application,
    [string]$Packager = 'cargo-packager',
    [string]$CrtDirectory,
    [string]$JdkHome = $env:JAVA_HOME
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
if (-not $Application) {
    $Application = Join-Path $root 'target/release/oneclient_app.exe'
}

$binary = Get-Item -LiteralPath $Application
$version = $binary.VersionInfo.ProductVersion
if ($binary.VersionInfo.ProductName -ne 'OneFOSSLauncher' -or $version -notmatch '^\d+\.\d+\.\d+(?:-[a-zA-Z0-9.-]+)?$') {
    throw 'Pass a built OneFOSSLauncher executable with a valid product version.'
}

$output = Join-Path $root 'target/windows-setup'
$staging = Join-Path $output ([Guid]::NewGuid().ToString('N'))
$crt = Join-Path $staging 'runtime'
New-Item -ItemType Directory -Path $staging -Force | Out-Null
$localCosmetics = Join-Path $staging 'OneFOSSLocalCosmetics.jar'
$cosmeticsArguments = @('--output', $localCosmetics)
if ($JdkHome) { $cosmeticsArguments += @('--jdk-home', $JdkHome) }
& python (Join-Path $root 'local-cosmetics/build.py') @cosmeticsArguments
if ($LASTEXITCODE -ne 0) { throw 'Could not build the local cosmetics add-on.' }

$crtArguments = @('--arch', 'x64', '--stage-only', '--out-dir', $crt)
if ($CrtDirectory) { $crtArguments += @('--crt-dir', $CrtDirectory) }
& python (Join-Path $PSScriptRoot 'bundle-crt.py') @crtArguments
if ($LASTEXITCODE -ne 0) { throw 'Could not stage the Windows runtime.' }

$runtimeFiles = @(Get-ChildItem -LiteralPath $crt -Filter '*.dll' -File)
if ($runtimeFiles.Count -eq 0) { throw 'The Windows runtime directory is empty.' }
$resources = @(
    foreach ($dll in $runtimeFiles) {
        $signature = Get-AuthenticodeSignature -LiteralPath $dll.FullName
        if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') {
            throw "Unexpected signature on runtime file $($dll.Name)."
        }
        @{ src = $dll.FullName; target = $dll.Name }
    }
)
$resources += @(
    @{ src = $localCosmetics; target = 'local-cosmetics/OneFOSSLocalCosmetics.jar' }
    @{ src = (Join-Path $root 'LICENSE'); target = 'LICENSE' }
    @{ src = (Join-Path $root 'ATTRIBUTION.md'); target = 'ATTRIBUTION.md' }
    @{ src = (Join-Path $root 'packages/oneclient_app/assets/fonts/Poppins/OFL.txt'); target = 'licenses/Poppins-OFL.txt' }
    @{ src = (Join-Path $root 'packages/oneclient_app/assets/fonts/JetBrainsMono/OFL.txt'); target = 'licenses/JetBrainsMono-OFL.txt' }
    @{ src = (Join-Path $root 'packages/oneclient_app/assets/fonts/JetBrainsMono/AUTHORS.txt'); target = 'licenses/JetBrainsMono-AUTHORS.txt' }
)

Copy-Item -LiteralPath $binary.FullName -Destination (Join-Path $staging 'OneFOSSLauncher.exe')
$configPath = Join-Path $staging 'packager.json'
@{
    name = 'onefoss-launcher'
    productName = 'OneFOSSLauncher'
    identifier = 'io.github.MrCool-888.OneFOSSLauncher'
    version = $version
    publisher = 'OneFOSSLauncher contributors'
    homepage = 'https://github.com/MrCool-888/OneFOSSLauncher'
    formats = @('nsis')
    targetTriple = 'x86_64-pc-windows-msvc'
    outDir = $staging
    binariesDir = $staging
    binaries = @(@{ path = 'OneFOSSLauncher'; main = $true })
    icons = @((Join-Path $root 'packages/oneclient_app/icons/icon.ico'))
    resources = $resources
    nsis = @{ installMode = 'currentUser' }
} | ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8 -LiteralPath $configPath

& $Packager --config $configPath --formats nsis
if ($LASTEXITCODE -ne 0) { throw 'NSIS packaging failed.' }
$built = @(Get-ChildItem -LiteralPath $staging -Filter '*-setup.exe' -File)
if ($built.Count -ne 1) { throw "Expected one installer, found $($built.Count)." }
$setup = Join-Path $output "OneFOSSLauncher-$version-windows-x64-setup.exe"
Copy-Item -LiteralPath $built[0].FullName -Destination $setup
Write-Output $setup
