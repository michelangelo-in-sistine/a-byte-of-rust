<#
.SYNOPSIS
    A Byte of Rust - Windows PowerShell 构建脚本
.DESCRIPTION
    一键构建 PDF/EPUB/HTML, 验证示例编译, 清理构建产物
.PARAMETER Target
    构建目标: pdf / epub / html / check / all / clean / deps
.EXAMPLE
    .\build.ps1 -Target pdf
.EXAMPLE
    .\build.ps1 -Target all
#>

[CmdletBinding()]
param(
    [ValidateSet("pdf", "epub", "html", "check", "all", "clean", "deps")]
    [string]$Target = "all"
)

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$srcDir = Join-Path $root "src"
$exDir = Join-Path $root "examples"
$buildDir = Join-Path $root "build"
$doxyOut = Join-Path $root "doxygen"
$project = "a-byte-of-rust"

function Test-Command {
    param([string]$Name)
    $cmd = Get-Command $Name -ErrorAction SilentlyContinue
    return [bool]$cmd
}

function Show-Deps {
    Write-Host "=== 工具链检查 ===" -ForegroundColor Cyan
    Write-Host ("doxygen:    " + (if (Test-Command "doxygen") { "OK" } else { "未安装" }))
    Write-Host ("xelatex:    " + (if (Test-Command "xelatex") { "OK" } else { "未安装" }))
    Write-Host ("pandoc:     " + (if (Test-Command "pandoc") { "OK" } else { "未安装" }))
    Write-Host ("rustc:      " + (if (Test-Command "rustc") { "OK" } else { "未安装" }))
    Write-Host ("cargo:      " + (if (Test-Command "cargo") { "OK" } else { "未安装" }))
    Write-Host "==================" -ForegroundColor Cyan
}

function New-BuildDir {
    if (-not (Test-Path $buildDir)) {
        New-Item -ItemType Directory -Path $buildDir | Out-Null
    }
}

function Build-Pdf {
    if (-not (Test-Command "doxygen")) { Write-Error "doxygen 未安装, 请从 https://www.doxygen.nl/download.html 下载"; return }
    if (-not (Test-Command "xelatex")) { Write-Error "xelatex 未安装, 请安装 TeX Live (Windows 推荐 MiKTeX)"; return }
    New-BuildDir
    Write-Host ">>> 步骤 1/3: Doxygen 生成 LaTeX" -ForegroundColor Green
    Push-Location $root
    doxygen Doxyfile | Out-Null
    Pop-Location
    Write-Host ">>> 步骤 2/3: XeLaTeX 编译 PDF (3 轮确保目录/引用)" -ForegroundColor Green
    $latexDir = Join-Path $doxyOut "latex"
    Push-Location $latexDir
    for ($i = 1; $i -le 3; $i++) {
        xelatex -interaction=nonstopmode refman.tex | Out-Null
    }
    Pop-Location
    Write-Host ">>> 步骤 3/3: 移动 PDF" -ForegroundColor Green
    Move-Item -Force (Join-Path $latexDir "refman.pdf") (Join-Path $buildDir "$project.pdf")
    Write-Host "[OK] PDF 已生成: $buildDir\$project.pdf" -ForegroundColor Green
}

function Build-Epub {
    if (-not (Test-Command "pandoc")) {
        Write-Warning "pandoc 未安装, 尝试 winget/choco 安装..."
        if (Test-Command "winget") {
            winget install JohnMacFarlane.Pandoc --accept-source-agreements --accept-package-agreements
        } elseif (Test-Command "choco") {
            choco install pandoc -y
        } else {
            Write-Error "pandoc 未安装且无包管理器, 请手动安装: https://pandoc.org/installing.html"
            return
        }
    }
    New-BuildDir
    Write-Host ">>> pandoc 合并 src/*.md -> EPUB" -ForegroundColor Green
    $mdFiles = Get-ChildItem -Path $srcDir -Filter "*.md" | Sort-Object Name | ForEach-Object { $_.FullName }
    Push-Location $root
    pandoc $mdFiles -o "$buildDir\$project.epub" `
        --from "markdown+yaml_metadata_block+implicit_figures" `
        --to epub3 `
        --toc --toc-depth=2 `
        --epub-chapter-level=1 `
        --metadata title="A Byte of Rust" `
        --metadata lang="zh-CN" `
        --metadata creator="lvhaifeng"
    Pop-Location
    Write-Host "[OK] EPUB 已生成: $buildDir\$project.epub" -ForegroundColor Green
}

function Build-Html {
    if (-not (Test-Command "doxygen")) { Write-Error "doxygen 未安装"; return }
    Write-Host ">>> Doxygen 生成 HTML" -ForegroundColor Green
    Push-Location $root
    doxygen Doxyfile | Out-Null
    Pop-Location
    Write-Host "[OK] HTML 已生成: $doxyOut\html\index.html" -ForegroundColor Green
}

function Check-Examples {
    if (-not (Test-Command "rustc")) { Write-Error "rustc 未安装"; return }
    Write-Host ">>> 验证 examples/*.rs 全部可编译 (Rust 2024 edition)" -ForegroundColor Green
    $rsFiles = Get-ChildItem -Path $exDir -Recurse -Filter "*.rs"
    $okCount = 0; $failCount = 0
    foreach ($f in $rsFiles) {
        Write-Host ("  compiling: " + $f.Name)
        $tmp = [System.IO.Path]::GetTempFileName()
        $output = & rustc --edition 2024 --crate-type bin $f.FullName -o $tmp 2>&1
        Remove-Item $tmp -ErrorAction SilentlyContinue
        if ($LASTEXITCODE -eq 0) {
            $okCount++
        } else {
            $failCount++
            Write-Host ("    FAILED: " + $output) -ForegroundColor Red
        }
    }
    Write-Host ("[OK] $okCount 通过, $failCount 失败") -ForegroundColor $(if ($failCount -eq 0) { "Green" } else { "Red" })
}

function Clear-Build {
    Write-Host ">>> 清理构建产物" -ForegroundColor Yellow
    if (Test-Path $buildDir) {
        Get-ChildItem $buildDir -File | Remove-Item -Force
    }
    $latexDir = Join-Path $doxyOut "latex"
    $htmlDir = Join-Path $doxyOut "html"
    if (Test-Path $latexDir) { Remove-Item -Recurse -Force $latexDir }
    if (Test-Path $htmlDir) { Remove-Item -Recurse -Force $htmlDir }
    Write-Host "[OK] 已清理" -ForegroundColor Green
}

switch ($Target) {
    "deps"  { Show-Deps }
    "pdf"   { Build-Pdf }
    "epub"  { Build-Epub }
    "html"  { Build-Html }
    "check" { Check-Examples }
    "clean" { Clear-Build }
    "all"   { Build-Pdf; Build-Epub; Build-Html }
}