#!/usr/bin/env pwsh
<#
.SYNOPSIS
    mech-toolbox 一键构建、校验、发布 GitHub Release 与推送 johnhowe.online 更新源脚本（pwsh 7+）。

.EXAMPLE
    # 仅本地构建与生成 latest.json / SHA256SUMS.txt 预演（不推送远程）
    pwsh ./scripts/release.ps1 -Notes "新增在线检查更新与便携单文件原地升级" -DryRun

    # 正式发布（默认服务器仅托管 ~1KB 的 latest.json，安装包 100% 走 GitHub Releases，0 服务器包流量）
    pwsh ./scripts/release.ps1 -Notes "新增在线检查更新与便携单文件原地升级"

    # 可选：若希望服务器仅在 GitHub 不可达时作为 fallback_url 兜底（平时仍 0 流量）
    pwsh ./scripts/release.ps1 -Notes "..." -FallbackMirrorOnServer
#>
[CmdletBinding()]
param(
    [string]$Notes = "",
    [string]$NotesFile = "",
    [string]$MinSupportedVersion = "2.0.0",
    [switch]$Mandatory,
    [switch]$FallbackMirrorOnServer,
    [string]$SshHost = "62.234.0.69",
    [string]$RemoteUpdatesRoot = "/opt/1panel/apps/openresty/openresty/www/sites/johnhowe.online/updates",
    [string]$BaseUpdatesUrl = "https://johnhowe.online/updates",
    [string]$GithubRepo = "johnhowe197/mech-toolbox",
    [switch]$SkipBuild,
    [switch]$SkipGithub,
    [switch]$SkipServer,
    [switch]$DryRun
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$TauriAppDir = Join-Path $RepoRoot "tauri-app"
$SrcTauriDir = Join-Path $TauriAppDir "src-tauri"
$PortableDir = Join-Path $SrcTauriDir "portable"
$ReleaseOutDir = Join-Path $RepoRoot "dist\release"

function Read-CargoVersion([string]$Path) {
    $raw = Get-Content -Path $Path -Raw -Encoding UTF8
    if ($raw -match '(?m)^version\s*=\s*"([^"]+)"') {
        return $Matches[1]
    }
    throw "无法从 $Path 解析版本号"
}

Write-Host "==> [1/6] 校验多处版本号一致性..." -ForegroundColor Cyan
$vRoot = Read-CargoVersion (Join-Path $RepoRoot "Cargo.toml")
$vTauriCargo = Read-CargoVersion (Join-Path $SrcTauriDir "Cargo.toml")
$vPortable = Read-CargoVersion (Join-Path $PortableDir "Cargo.toml")
$vTauriConf = (Get-Content (Join-Path $SrcTauriDir "tauri.conf.json") -Raw -Encoding UTF8 | ConvertFrom-Json).version
$vPkg = (Get-Content (Join-Path $TauriAppDir "package.json") -Raw -Encoding UTF8 | ConvertFrom-Json).version

$versions = @{
    "Cargo.toml" = $vRoot
    "tauri-app/src-tauri/Cargo.toml" = $vTauriCargo
    "tauri-app/src-tauri/portable/Cargo.toml" = $vPortable
    "tauri-app/src-tauri/tauri.conf.json" = $vTauriConf
    "tauri-app/package.json" = $vPkg
}
$uniqueVersions = @($versions.Values | Select-Object -Unique)
if ($uniqueVersions.Count -ne 1) {
    $versions.GetEnumerator() | ForEach-Object { Write-Host "  $($_.Key) = $($_.Value)" -ForegroundColor Yellow }
    throw "版本号不一致，请先统一所有文件版本号后再发布！"
}
$Version = $uniqueVersions[0]
$Tag = "v$Version"
Write-Host "    统一版本号：$Version ($Tag)" -ForegroundColor Green

if ($NotesFile) {
    $Notes = (Get-Content -Path $NotesFile -Raw -Encoding UTF8).Trim()
}
if (-not $Notes) {
    $Notes = "机械传动件计算工具箱 $Tag 正式发布。"
}

if (-not $SkipBuild) {
    Write-Host "==> [2/6] 构建前端 + 运行 Rust 单元测试 + 编译便携单文件 EXE..." -ForegroundColor Cyan
    Push-Location $TauriAppDir
    try {
        npm run build
        if ($LASTEXITCODE -ne 0) { throw "前端构建失败" }
    } finally { Pop-Location }

    Push-Location $SrcTauriDir
    try {
        cargo test
        if ($LASTEXITCODE -ne 0) { throw "Rust 单元测试失败" }
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "Tauri 后端 Release 构建失败" }
    } finally { Pop-Location }

    Push-Location $PortableDir
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "便携单文件外壳构建失败" }
    } finally { Pop-Location }
}

$PortableExe = Join-Path $PortableDir "target\release\mech-toolbox-portable.exe"
if (-not (Test-Path $PortableExe)) {
    throw "未找到构建产物：$PortableExe"
}

Write-Host "==> [3/6] 整理发布产物、计算 SHA-256 并生成 latest.json..." -ForegroundColor Cyan
New-Item -ItemType Directory -Path $ReleaseOutDir -Force | Out-Null
$AssetFilename = "mech-toolbox-$Tag-windows-x64.exe"
$AssetPath = Join-Path $ReleaseOutDir $AssetFilename
Copy-Item -Path $PortableExe -Destination $AssetPath -Force

$Sha256 = (Get-FileHash -Path $AssetPath -Algorithm SHA256).Hash.ToLowerInvariant()
$FileSize = (Get-Item -Path $AssetPath).Length
$PubDate = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")

$ShaSumsPath = Join-Path $ReleaseOutDir "SHA256SUMS.txt"
"$($Sha256.ToUpperInvariant())  $AssetFilename" | Set-Content -Path $ShaSumsPath -Encoding UTF8

$GithubDownloadUrl = "https://github.com/$GithubRepo/releases/download/$Tag/$AssetFilename"
$MirrorUrl = "$BaseUpdatesUrl/packages/mech-toolbox/$AssetFilename"
# 默认安装包 100% 走 GitHub Releases（0 服务器带宽压力）；仅在显式开启 -FallbackMirrorOnServer 时将服务器作为备用兜底源
$PrimaryUrl = $GithubDownloadUrl
$FallbackUrl = if ($FallbackMirrorOnServer) { $MirrorUrl } else { $null }

$AssetEntry = [ordered]@{
    kind = "portable_exe"
    filename = $AssetFilename
    url = $PrimaryUrl
    sha256 = $Sha256
    size = $FileSize
}
if ($FallbackUrl) {
    $AssetEntry["fallback_url"] = $FallbackUrl
}

$ManifestObj = [ordered]@{
    schema_version = 1
    app = "mech-toolbox"
    version = $Version
    channel = "stable"
    min_supported_version = $MinSupportedVersion
    mandatory = [bool]$Mandatory
    pub_date = $PubDate
    notes = $Notes
    release_page = "https://github.com/$GithubRepo/releases/tag/$Tag"
    assets = [ordered]@{
        windows_x64 = $AssetEntry
    }
}
$LatestJsonPath = Join-Path $ReleaseOutDir "latest.json"
$ManifestObj | ConvertTo-Json -Depth 6 | Set-Content -Path $LatestJsonPath -Encoding UTF8

Write-Host "    产物：$AssetPath ($FileSize 字节)" -ForegroundColor Green
Write-Host "    SHA256：$Sha256" -ForegroundColor Green
Write-Host "    清单：$LatestJsonPath" -ForegroundColor Green

if ($DryRun) {
    Write-Host "==> DryRun 模式结束，未推送到 GitHub 或服务器。" -ForegroundColor Yellow
    exit 0
}

if (-not $SkipGithub) {
    Write-Host "==> [4/6] 发布到 GitHub Releases ($Tag)..." -ForegroundColor Cyan
    gh release view $Tag -R $GithubRepo *> $null
    if ($LASTEXITCODE -eq 0) {
        gh release upload $Tag $AssetPath $ShaSumsPath $LatestJsonPath -R $GithubRepo --clobber
    } else {
        gh release create $Tag $AssetPath $ShaSumsPath $LatestJsonPath -R $GithubRepo `
            --title "$Tag — 机械传动件计算工具箱" `
            --notes $Notes
    }
    if ($LASTEXITCODE -ne 0) { throw "GitHub Release 发布失败" }
}

if (-not $SkipServer) {
    Write-Host "==> [5/6] 原子推送到 $SshHost ($RemoteUpdatesRoot)..." -ForegroundColor Cyan
    if ($FallbackMirrorOnServer) {
        $remotePkg = "$RemoteUpdatesRoot/packages/mech-toolbox/$AssetFilename"
        scp $AssetPath "${SshHost}:${remotePkg}.tmp"
        if ($LASTEXITCODE -ne 0) { throw "上传备用镜像安装包失败" }
        ssh $SshHost "mv '$remotePkg.tmp' '$remotePkg' && chmod 644 '$remotePkg'"
        if ($LASTEXITCODE -ne 0) { throw "原子切换备用镜像安装包失败" }
    }

    $remoteJson = "$RemoteUpdatesRoot/mech-toolbox/latest.json"
    scp $LatestJsonPath "${SshHost}:${remoteJson}.tmp"
    if ($LASTEXITCODE -ne 0) { throw "上传 latest.json 失败" }
    ssh $SshHost "mv '$remoteJson.tmp' '$remoteJson' && chmod 644 '$remoteJson'"
    if ($LASTEXITCODE -ne 0) { throw "原子切换 latest.json 失败" }

    Write-Host "==> [6/6] 线上验活..." -ForegroundColor Cyan
    $liveJson = curl.exe -fsS "$BaseUpdatesUrl/mech-toolbox/latest.json" | ConvertFrom-Json
    if ($liveJson.version -ne $Version) {
        throw "线上 latest.json 版本不匹配：期望 $Version，实际 $($liveJson.version)"
    }
    $headCode = curl.exe -sS -I -L -o NUL -w "%{http_code}" $PrimaryUrl
    if ($headCode -ne "200") {
        throw "主下载地址校验失败（HTTP $headCode）：$PrimaryUrl"
    }
    Write-Host "    验活通过！线上版本：$($liveJson.version)，主源 HTTP $headCode" -ForegroundColor Green
}
