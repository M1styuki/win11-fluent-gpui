param(
    [string]$SrcDir = ".",
    [string[]]$AllowColorFiles = @("theme.rs", "hints.rs")
)

$ErrorActionPreference = "Stop"
if (-not (Test-Path $SrcDir)) {
    Write-Error "Source directory not found: $SrcDir"
    exit 1
}

$files = Get-ChildItem -Path $SrcDir -Filter "*.rs" -Recurse | Sort-Object FullName
if ($files.Count -eq 0) {
    Write-Error "No .rs files found under $SrcDir"
    exit 1
}

$failures = [System.Collections.Generic.List[string]]::new()
$warnings = [System.Collections.Generic.List[string]]::new()

foreach ($file in $files) {
    $raw = Get-Content -Path $file.FullName -Raw
    $lines = Get-Content -Path $file.FullName

    # 1. Hardcoded color literals outside allowed token files
    if ($AllowColorFiles -notcontains $file.Name) {
        for ($i = 0; $i -lt $lines.Count; $i++) {
            $line = $lines[$i]
            if ($line -match '^\s*//') { continue }
            if ($line -match '\b(rgb|rgba|hsla)\s*\(') {
                $failures.Add("COLOR_LITERAL $($file.FullName):$($i + 1): $($line.Trim())")
            }
        }
    }

    # 2. Circular GPUI quad fallback inside per-corner fill
    for ($i = 0; $i -lt $lines.Count; $i++) {
        $line = $lines[$i]
        if ($line -match '^\s*//') { continue }
        if ($line -match 'paint_quad\([^\n]*corner_radii\(corners\)') {
            $failures.Add("QUAD_CORNERS $($file.FullName):$($i + 1): $($line.Trim())")
        }
    }

    # 3. Combining .bg(...) and .rounded*(...) in the same element builder chain
    $cleanLines = $lines | ForEach-Object { if ($_ -match '^\s*//') { "" } else { $_ } }
    $normalized = $cleanLines -join "`n"
    $segments = $normalized -split ';|\.child\(|\.children\('
    foreach ($seg in $segments) {
        if ($seg -match '\.bg\(' -and $seg -match '\.rounded(?:_[tb]|[lr]{2})?\(' -and $seg -notmatch 'ButtonRounded::None') {
            $snippet = ($seg.Trim() -replace '\s+', ' ')
            if ($snippet.Length -gt 120) { $snippet = $snippet.Substring(0, 120) + "..." }
            $failures.Add("BG_WITH_ROUNDED $($file.FullName): $snippet")
        }
    }

    # 4. Warning when show:false uses raw Win32 ShowWindow without window.activate_window()
    if ($raw -match 'show:\s*false' -and $raw -match 'ShowWindow\s*\(' -and $raw -notmatch 'activate_window\s*\(') {
        $warnings.Add("SHOW_FALSE_BYPASS $($file.FullName): uses show:false + Win32 ShowWindow without window.activate_window() (ensure initial bounds/placement is explicitly applied)")
    }

    # 5. Blocking thread::sleep in GPUI UI visual tests
    if ($raw -match '(VisualTestContext|TestAppContext)' -and $raw -match 'thread::sleep\s*\(') {
        for ($i = 0; $i -lt $lines.Count; $i++) {
            $line = $lines[$i]
            if ($line -match 'thread::sleep\s*\(') {
                $failures.Add("THREAD_SLEEP_IN_UI_TEST $($file.FullName):$($i + 1): $($line.Trim())")
            }
        }
    }
}

foreach ($w in $warnings) {
    Write-Warning $w
}

if ($failures.Count -gt 0) {
    foreach ($f in $failures) {
        Write-Output "FAIL: $f"
    }
    exit 1
}

Write-Output "WIN11_GPUI_AUDIT_OK ($($files.Count) files checked under $SrcDir)"
exit 0
