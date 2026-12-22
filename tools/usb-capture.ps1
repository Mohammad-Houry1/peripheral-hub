# Records what NGENUITY and Glorious CORE send to the keyboard and mouse, so Peripheral Hub can
# learn the same commands. Run in an administrator PowerShell after a restart (USBPcap's driver
# only attaches at boot). Every USB root hub is recorded, with a timestamp for each step.
# Keystrokes typed while it runs are in the recording too: don't type passwords.
# -Device auto: no prompts. Whoever drives the vendor apps writes steps.csv in the output folder
# (named in %USERPROFILE%\PeripheralHub-captures\current.txt) and creates a file named "stop" there to end the recording.
param([ValidateSet('keyboard', 'mouse', 'auto')][string]$Device = 'keyboard')

$cmd = 'C:\Program Files\USBPcap\USBPcapCMD.exe'
if (-not ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole('Administrators')) {
    throw 'Run this from an administrator PowerShell.'
}
if ((Get-CimInstance Win32_SystemDriver -Filter "Name='USBPcap'").State -ne 'Running') {
    throw 'USBPcap is not running yet. Restart the PC, then run this again.'
}
if (Get-Process peripheral-hub* -ErrorAction SilentlyContinue) {
    throw 'Exit Peripheral Hub first (tray icon > Exit) so its own traffic stays out of the recording.'
}

$steps = @{
    auto     = @()
    keyboard = @(
        'Open NGENUITY and wait until it shows the keyboard. Decline any firmware update.'
        'Set the whole keyboard to solid RED, then save it to the keyboard in onboard profile 1.'
        'Set solid BLUE and save it to onboard profile 2.'
        'Set any effect you like with a different color and save it to onboard profile 3.'
        'Switch the keyboard to onboard profile 1 from NGENUITY.'
        'In Game Mode settings, block only the Windows key, and save.'
        'Remap Caps Lock to Escape, and save.'
        'Record a macro (type: a b c) on F12, and save.'
        'Undo the remap and macro (back to defaults), and save.'
        'Close NGENUITY completely (tray icon too).'
    )
    mouse = @(
        'Open Glorious CORE and wait until it shows the mouse. Decline any firmware update.'
        'Change DPI stage 1 to 450 and apply.'
        'Change the color of DPI stage 1 to red and apply.'
        'Change polling rate to 500 Hz and apply.'
        'Change input latency to a different value and apply.'
        'Change debounce time to 12 ms and apply.'
        'Change lift-off distance to 2 mm and apply.'
        'Turn on separate wired and wireless brightness, set wireless to 20%, and apply.'
        'Remap the front side button to the keystroke A, and apply.'
        'Assign a macro (type: a b c) to the back side button, and apply.'
        'Restore the settings you had before (DPI, polling, buttons), and apply.'
        'Close Glorious CORE completely (tray icon too).'
    )
}[$Device]

# Outside OneDrive on purpose: the raw recording holds every USB device's traffic, headset audio
# included. Only the keyboard and mouse packets are kept after analysis.
$base = Join-Path $env:USERPROFILE 'PeripheralHub-captures'
$out = Join-Path $base "$Device-$(Get-Date -Format yyyyMMdd-HHmmss)"
New-Item -ItemType Directory -Force $out | Out-Null
# One recorder per root hub; those that don't exist exit straight away.
$jobs = foreach ($h in 1..10) {
    Start-Process $cmd -WindowStyle Hidden -PassThru -ArgumentList `
        "-d \\.\USBPcap$h -o `"$out\hub$h.pcap`" -A --inject-descriptors -s 1024 -b 1048576"
}
Start-Sleep 2
if ($Device -eq 'auto') {
    (Resolve-Path $out).Path | Set-Content -Encoding utf8 "$base\current.txt"
    Write-Host "Recording to $out. Leave this window open; it closes itself when the recording ends."
    while (-not (Test-Path "$out\stop")) { Start-Sleep 1 }
    $jobs | Stop-Process -ErrorAction SilentlyContinue
    Remove-Item "$out\stop"
    Get-ChildItem $out -Filter *.pcap | Where-Object Length -le 24 | Remove-Item
    exit
}
$marks = [Collections.Generic.List[string]]::new()
$marks.Add('step,unix_ms,action')
Write-Host "Recording to $out`nDo each step, then press Enter. Leave about 3 seconds between steps.`n"
for ($i = 0; $i -lt $steps.Count; $i++) {
    $marks.Add("$($i + 1),$([DateTimeOffset]::Now.ToUnixTimeMilliseconds()),start")
    Read-Host "Step $($i + 1)/$($steps.Count): $($steps[$i])"
    $marks.Add("$($i + 1),$([DateTimeOffset]::Now.ToUnixTimeMilliseconds()),done")
}
Start-Sleep 3
$jobs | Stop-Process -ErrorAction SilentlyContinue
$marks | Set-Content -Encoding utf8 "$out\steps.csv"
$steps | Set-Content -Encoding utf8 "$out\steps.txt"
Get-ChildItem $out | Where-Object Length -le 24 | Remove-Item
Write-Host "`nDone. Saved to $out"
Get-ChildItem $out | Format-Table Name, Length -AutoSize
