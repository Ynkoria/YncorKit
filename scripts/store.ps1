param(
    [Parameter(Mandatory)][string]$Identity,
    [Parameter(Mandatory)][string]$Publisher,
    [Parameter(Mandatory)][string]$Program,
    [string]$Version = '1.0.0.0'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$tools = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64" | Sort-Object FullName | Select-Object -Last 1
$folder = Join-Path $root 'target\store\package'
$output = Join-Path $root "target\store\YncorKit-$Version-x64.msix"
if (Test-Path $folder) { Remove-Item -Recurse -Force $folder }
New-Item -ItemType Directory -Force "$folder\assets" | Out-Null
Copy-Item $Program "$folder\YncorKit.exe"
Copy-Item "$root\LICENSE", "$root\NOTICE", "$root\THIRD-PARTY-LICENSES.txt" $folder
Copy-Item "$root\assets\store\*.png" "$folder\assets"
$manifest = [IO.File]::ReadAllText("$root\packaging\AppxManifest.xml")
$manifest = $manifest.Replace('{IDENTITY}', $Identity).Replace('{PUBLISHER}', $Publisher).Replace('{VERSION}', $Version)
[IO.File]::WriteAllText("$folder\AppxManifest.xml", $manifest)
$config = Join-Path $root 'target\store\resources.xml'
& "$($tools.FullName)\makepri.exe" createconfig /cf $config /dq en-US /pv 10.0.0 /o
$settings = [xml][IO.File]::ReadAllText($config)
$packaging = $settings.resources.SelectSingleNode('packaging')
if ($packaging) { $settings.resources.RemoveChild($packaging) | Out-Null }
$settings.Save($config)
& "$($tools.FullName)\makepri.exe" new /pr $folder /cf $config /mn "$folder\AppxManifest.xml" /of "$folder\resources.pri" /o
if ($LASTEXITCODE -ne 0) { throw 'Resource index failed' }
& "$($tools.FullName)\makeappx.exe" pack /d $folder /p $output /o
if ($LASTEXITCODE -ne 0) { throw 'Packaging failed' }
