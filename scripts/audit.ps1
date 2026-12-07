param(
    [string]$SrcDir = ".",
    [string[]]$AllowColorFiles = @("theme.rs")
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
    $isControlsFile = $file.FullName -match '[\\/]controls[\\/]'

    for ($i = 0; $i -lt $lines.Count; $i++) {
        $line = $lines[$i]
        if ($line -match '^\s*//') { continue }

        # 1. Hardcoded color literals outside allowed token files
        if ($AllowColorFiles -notcontains $file.Name -and $line -match '\b(rgb|rgba|hsla)\s*\(') {
            $failures.Add("COLOR_LITERAL $($file.FullName):$($i + 1): $($line.Trim())")
        }

        # 2. Circular GPUI quad fallback inside per-corner fill
        if ($line -match 'paint_quad\([^\n]*corner_radii\(corners\)') {
            $failures.Add("QUAD_CORNERS $($file.FullName):$($i + 1): $($line.Trim())")
        }

        # 7. ButtonCustomVariant::color draws opaque default button fill
        if ($line -match 'ButtonCustomVariant::color\b') {
            $failures.Add("BUTTON_CUSTOM_COLOR $($file.FullName):$($i + 1): $($line.Trim())")
        }

        # 9. HighlightRing fading to transparent 0.0 instead of Preset B
        if ($line -match 'linear_color_stop\([^\n]*\.opacity\(\s*0(?:\.0*)?\s*\)') {
            $failures.Add("HIGHLIGHT_FADE_TO_ZERO $($file.FullName):$($i + 1): $($line.Trim())")
        }

        # 10. Variable-width FitSelected dropdown instead of strict equal-width Fit
        if ($line -match 'SelectWidth::FitSelected\b') {
            $failures.Add("SELECT_FIT_SELECTED $($file.FullName):$($i + 1): $($line.Trim())")
        }

        # 11. Unused wrapper suppression inside controls/
        if ($isControlsFile -and $line -match '#\[allow\(dead_code\)\]') {
            $failures.Add("CONTROLS_DEAD_CODE $($file.FullName):$($i + 1): $($line.Trim())")
        }
    }

    # Builder-segment checks
    $cleanLines = $lines | ForEach-Object { if ($_ -match '^\s*//') { "" } else { $_ } }
    $normalized = $cleanLines -join "`n"
    $segments = $normalized -split ';|\.child\(|\.children\('
    foreach ($seg in $segments) {
        $hasRounded = ($seg -match '\.rounded(?:_[tb]|[lr]{2}|_lg|_md|_sm|_xl|_xs)?\(') -and ($seg -notmatch 'ButtonRounded::None')

        # 3. Combining .bg(...) and .rounded*(...) in the same element builder chain
        if ($seg -match '\.bg\(' -and $hasRounded) {
            $snippet = ($seg.Trim() -replace '\s+', ' ')
            if ($snippet.Length -gt 120) { $snippet = $snippet.Substring(0, 120) + "..." }
            $failures.Add("BG_WITH_ROUNDED $($file.FullName): $snippet")
        }

        # 6. Combining .rounded*(...) with single-side borders (.border_t_1 / .border_b_1 / etc.)
        if ($hasRounded -and $seg -match '\.border_[tblr](?:_\d+)?\(') {
            $snippet = ($seg.Trim() -replace '\s+', ' ')
            if ($snippet.Length -gt 120) { $snippet = $snippet.Substring(0, 120) + "..." }
            $failures.Add("ROUNDED_SINGLE_SIDE_BORDER $($file.FullName): $snippet")
        }

        # 8. Using gpui_kit::Button default variants or shadow/outline on Button::new (titlebar .ghost() exempt)
        if ($seg -match 'Button::new\(' -and $seg -match '\.(?:secondary|primary|danger|outline|shadow_2xs)\s*\(') {
            $snippet = ($seg.Trim() -replace '\s+', ' ')
            if ($snippet.Length -gt 120) { $snippet = $snippet.Substring(0, 120) + "..." }
            $failures.Add("BUTTON_DEFAULT_VARIANT $($file.FullName): $snippet")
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
