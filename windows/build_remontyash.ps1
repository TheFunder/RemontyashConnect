# Automated local Windows build script for Remontyash (Rust + egui + Zapret 2.0 + Inno Setup 6)
$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$CoreDir = Join-Path $ScriptDir "core"
$SingboxDir = Join-Path $CoreDir "sing-box-extended"
$RuleSetsDir = Join-Path $CoreDir "rule-sets"
$RedistDir = Join-Path $CoreDir "redist"
New-Item -ItemType Directory -Force -Path $CoreDir, $SingboxDir, $RuleSetsDir, $RedistDir | Out-Null

$Headers = @{ "User-Agent" = "Remontyash-Builder" }

function Ensure-CoreFiles {
    $TempDir = Join-Path $env:TEMP "remontyash-core-dl"
    New-Item -ItemType Directory -Force -Path $TempDir | Out-Null

    if (-not (Test-Path (Join-Path $CoreDir "xray.exe"))) {
        Write-Host "Downloading Xray-core..."
        $xray = Invoke-RestMethod "https://api.github.com/repos/XTLS/Xray-core/releases/latest" -Headers $Headers
        $asset = $xray.assets | Where-Object { $_.name -eq "Xray-windows-64.zip" } | Select-Object -First 1
        $zip = Join-Path $TempDir "xray.zip"
        Invoke-WebRequest $asset.browser_download_url -OutFile $zip
        Expand-Archive $zip (Join-Path $TempDir "xray") -Force
        Copy-Item (Join-Path $TempDir "xray\xray.exe") (Join-Path $CoreDir "xray.exe") -Force
    }

    if (-not (Test-Path (Join-Path $SingboxDir "sing-box.exe")) -or -not (Test-Path (Join-Path $SingboxDir "libcronet.dll"))) {
        Write-Host "Downloading sing-box extended (with libcronet.dll)..."
        $sb = Invoke-RestMethod "https://api.github.com/repos/shtorm-7/sing-box-extended/releases/latest" -Headers $Headers
        $asset = $sb.assets | Where-Object { $_.name -like "*-windows-amd64.zip" } | Select-Object -First 1
        $zip = Join-Path $TempDir "singbox.zip"
        Invoke-WebRequest $asset.browser_download_url -OutFile $zip
        Expand-Archive $zip (Join-Path $TempDir "singbox") -Force
        $exe = Get-ChildItem (Join-Path $TempDir "singbox") -Recurse -Filter "sing-box.exe" | Select-Object -First 1
        Copy-Item $exe.FullName (Join-Path $SingboxDir "sing-box.exe") -Force
        Get-ChildItem (Join-Path $TempDir "singbox") -Recurse -Filter "*.dll" | ForEach-Object {
            Copy-Item $_.FullName (Join-Path $SingboxDir $_.Name) -Force
        }
    }

    if (-not (Test-Path (Join-Path $CoreDir "wintun.dll"))) {
        Write-Host "Downloading Wintun 0.14.1..."
        $zip = Join-Path $TempDir "wintun.zip"
        Invoke-WebRequest "https://www.wintun.net/builds/wintun-0.14.1.zip" -OutFile $zip
        Expand-Archive $zip (Join-Path $TempDir "wintun") -Force
        Copy-Item (Join-Path $TempDir "wintun\wintun\bin\amd64\wintun.dll") (Join-Path $CoreDir "wintun.dll") -Force
    }

    if (-not (Test-Path (Join-Path $CoreDir "geoip.dat")) -or -not (Test-Path (Join-Path $CoreDir "geosite.dat")) -or -not (Test-Path (Join-Path $CoreDir "lumen-geodata.json"))) {
        Write-Host "Downloading GeoIP / GeoSite & rule-sets..."
        $geo = Invoke-RestMethod "https://api.github.com/repos/runetfreedom/russia-v2ray-rules-dat/releases/latest" -Headers $Headers
        $geoTag = $geo.tag_name
        $geoBase = "https://github.com/runetfreedom/russia-v2ray-rules-dat/releases/download/$geoTag"
        Invoke-WebRequest "$geoBase/geoip.dat" -OutFile (Join-Path $CoreDir "geoip.dat")
        Invoke-WebRequest "$geoBase/geosite.dat" -OutFile (Join-Path $CoreDir "geosite.dat")
        $geoZip = Join-Path $TempDir "geodata-singbox.zip"
        $geoDir = Join-Path $TempDir "geodata-singbox"
        Invoke-WebRequest "$geoBase/sing-box.zip" -OutFile $geoZip
        Expand-Archive $geoZip -DestinationPath $geoDir -Force

        $ruleSetSources = [ordered]@{
            "geosite:category-ru" = "archive:rule-set-geosite/geosite-category-ru.srs"
            "geosite:ru-available-only-inside" = "archive:rule-set-geosite/geosite-ru-available-only-inside.srs"
            "geosite:ru-blocked" = "archive:rule-set-geosite/geosite-ru-blocked.srs"
            "geoip:ru" = "archive:rule-set-geoip/geoip-ru.srs"
            "geoip:ru-blocked" = "archive:rule-set-geoip/geoip-ru-blocked.srs"
            "geoip:ru-blocked-community" = "archive:rule-set-geoip/geoip-ru-blocked-community.srs"
        }
        $ruleSetHashes = [ordered]@{}
        foreach ($source in $ruleSetSources.Values) {
            $ruleSet = $source.Substring("archive:".Length)
            Copy-Item (Join-Path $geoDir $ruleSet) $RuleSetsDir -Force
            $filename = Split-Path $ruleSet -Leaf
            $ruleSetHashes[$filename] = (Get-FileHash (Join-Path $RuleSetsDir $filename) -Algorithm SHA256).Hash.ToLowerInvariant()
        }
        [ordered]@{
            schema = 3
            region = "russia"
            version = $geoTag
            rule_sets = $ruleSetSources
            sha256 = [ordered]@{
                "geoip.dat" = (Get-FileHash (Join-Path $CoreDir "geoip.dat") -Algorithm SHA256).Hash.ToLowerInvariant()
                "geosite.dat" = (Get-FileHash (Join-Path $CoreDir "geosite.dat") -Algorithm SHA256).Hash.ToLowerInvariant()
                "sing-box.zip" = (Get-FileHash $geoZip -Algorithm SHA256).Hash.ToLowerInvariant()
            }
            rule_set_sha256 = $ruleSetHashes
        } | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $CoreDir "lumen-geodata.json") -Encoding utf8
    }


    $vcRedist = Join-Path $RedistDir "vc_redist.x64.exe"
    if (-not (Test-Path $vcRedist)) {
        Write-Host "Downloading Microsoft Visual C++ Redistributable (x64)..."
        Invoke-WebRequest "https://aka.ms/vs/17/release/vc_redist.x64.exe" -OutFile $vcRedist
    }

    $mesaDir = Join-Path $RedistDir "mesa"
    if (-not (Test-Path (Join-Path $mesaDir "opengl32.dll")) -or -not (Test-Path (Join-Path $mesaDir "libgallium_wgl.dll"))) {
        Write-Host "Downloading Mesa3D OpenGL software fallback (x64)..."
        New-Item -ItemType Directory -Force -Path $mesaDir | Out-Null
        $mesaRel = Invoke-RestMethod "https://api.github.com/repos/pal1000/mesa-dist-win/releases/latest" -Headers $Headers
        $mesaAsset = $mesaRel.assets | Where-Object { $_.name -like "mesa3d-*-release-msvc.7z" } | Select-Object -First 1
        $mesaArchive = Join-Path $TempDir $mesaAsset.name
        Invoke-WebRequest $mesaAsset.browser_download_url -OutFile $mesaArchive
        tar -xf $mesaArchive -C $TempDir "x64/opengl32.dll" "x64/libgallium_wgl.dll"
        Copy-Item (Join-Path $TempDir "x64\opengl32.dll") (Join-Path $mesaDir "opengl32.dll") -Force
        Copy-Item (Join-Path $TempDir "x64\libgallium_wgl.dll") (Join-Path $mesaDir "libgallium_wgl.dll") -Force
    }

    $bundleScript = Join-Path $ScriptDir "scripts\bundle_regional_geodata.py"
    if (Test-Path $bundleScript) {
        python $bundleScript
    }
}

Ensure-CoreFiles

Write-Host "Building Remontyash.exe and Remontyash-Setup-windows-x64.exe..."
Push-Location $ScriptDir
try {
    python build.py
    if ($LASTEXITCODE -ne 0) {
        throw "build.py failed with exit code $LASTEXITCODE"
    }
} finally {
    Pop-Location
}

Write-Host "Done! Artifacts are in ..\rust\dist\"
