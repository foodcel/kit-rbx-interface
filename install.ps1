# Installs kit & rbx interface, or brings it up to date:  irm https://raw.githubusercontent.com/foodcel/kit-rbx-interface/main/install.ps1 | iex
# No admin rights, no questions. To take it away: delete kit-window.exe in %LOCALAPPDATA%\Programs\kit and the icon in the Start menu. kit itself lies in the same folder.
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue' # Windows PowerShell downloads many times slower with the bar
    $name = 'kit-window' # the program; `kit window` starts it by this name
    $to = Join-Path $env:LOCALAPPDATA 'Programs\kit'
    $temp = Join-Path ([IO.Path]::GetTempPath()) "$name-$PID"
    New-Item -ItemType Directory -Force $to, $temp | Out-Null
    try {
        $release = Invoke-RestMethod "https://api.github.com/repos/foodcel/kit-rbx-interface/releases/latest"
        $asset = $release.assets | Where-Object name -like '*-windows-x86_64.zip' | Select-Object -First 1
        if (-not $asset) { throw "$($release.tag_name) of $name has no file for Windows yet. Try again in some minutes" }
        $zip = Join-Path $temp 'it.zip'
        Invoke-WebRequest $asset.browser_download_url -OutFile $zip -UseBasicParsing
        if ($asset.digest -ne 'sha256:' + (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()) { throw "the download of $name is damaged. Try again" }
        Expand-Archive $zip $temp -Force
        $exe = Join-Path $to "$name.exe"
        # A program that runs can not be overwritten, only renamed
        Get-ChildItem $to -Filter "$name.old-*" | Remove-Item -Force -ErrorAction SilentlyContinue
        $old = "$name.old-$([DateTime]::Now.Ticks).exe"
        if (Test-Path $exe) { Rename-Item $exe $old }
        try { Move-Item (Join-Path $temp "$name.exe") $exe }
        catch {
            if (Test-Path (Join-Path $to $old)) { Rename-Item (Join-Path $to $old) "$name.exe" }
            throw
        }
        # Through the registry: the short way would write out every %NAME% in your PATH
        $key = Get-Item 'HKCU:\Environment'
        $path = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
        $kind = if ($key.GetValueNames() -contains 'Path') { $key.GetValueKind('Path') } else { 'ExpandString' }
        if (($path -split ';') -notcontains $to) {
            Set-ItemProperty 'HKCU:\Environment' Path ((@($path.TrimEnd(';'), $to) | Where-Object { $_ }) -join ';') -Type $kind
            [Environment]::SetEnvironmentVariable('foodcel_path', $null, 'User') # tells the programs that are open
        }
        if (($env:Path -split ';') -notcontains $to) { $env:Path += ";$to" }
        Write-Host "kit & rbx interface $($release.tag_name) is installed: $exe"
        $first = (Get-Command $name -ErrorAction SilentlyContinue).Source
        if ($first -and $first -ne $exe) { Write-Host "Careful: another $name comes first on your PATH: $first" }
        Remove-Item (Join-Path ([Environment]::GetFolderPath('Programs')) 'studio kit.lnk') -ErrorAction SilentlyContinue # its name before 1.0.1
        $link = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path ([Environment]::GetFolderPath('Programs')) 'kit & rbx interface.lnk'))
        $link.TargetPath = $exe
        $link.Save()
        Write-Host 'Open it:  "kit & rbx interface" in the Start menu, or: kit window' 
    } finally { Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue }
}
