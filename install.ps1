# Installs kit-window, or brings it up to date:  irm https://raw.githubusercontent.com/foodcel/kit-window/main/install.ps1 | iex
# No admin rights, no questions. To take it away: delete the folder, and its line in your PATH.
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue' # Windows PowerShell downloads many times slower with the bar
    $name = 'kit-window'
    $to = Join-Path $env:LOCALAPPDATA 'Programs\kit'
    $temp = Join-Path ([IO.Path]::GetTempPath()) "$name-$PID"
    New-Item -ItemType Directory -Force $to, $temp | Out-Null
    try {
        $release = Invoke-RestMethod "https://api.github.com/repos/foodcel/$name/releases/latest"
        $asset = $release.assets | Where-Object name -like '*-windows-x86_64.zip' | Select-Object -First 1
        if (-not $asset) { throw "$($release.tag_name) of $name has no file for Windows yet. Try again in some minutes" }
        $zip = Join-Path $temp 'it.zip'
        Invoke-WebRequest $asset.browser_download_url -OutFile $zip -UseBasicParsing
        if ($asset.digest -ne 'sha256:' + (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()) { throw "the download of $name is damaged. Try again" }
        Expand-Archive $zip $temp -Force
        $exe = Join-Path $to "$name.exe"
        # A program that runs can not be overwritten, only renamed
        Get-ChildItem $to -Filter "$name.old-*" | Remove-Item -Force -ErrorAction SilentlyContinue
        if (Test-Path $exe) { Rename-Item $exe "$name.old-$([DateTime]::Now.Ticks).exe" }
        Move-Item (Join-Path $temp "$name.exe") $exe
        # Through the registry: the short way would write out every %NAME% in your PATH
        $path = [string](Get-Item 'HKCU:\Environment').GetValue('Path', '', 'DoNotExpandEnvironmentNames')
        if (($path -split ';') -notcontains $to) {
            Set-ItemProperty 'HKCU:\Environment' Path ((@($path.TrimEnd(';'), $to) | Where-Object { $_ }) -join ';') -Type ExpandString
            [Environment]::SetEnvironmentVariable('foodcel_path', $null, 'User') # tells the programs that are open
        }
        if (($env:Path -split ';') -notcontains $to) { $env:Path += ";$to" }
        Write-Host "$name $($release.tag_name) is installed: $exe"
        $first = (Get-Command $name -ErrorAction SilentlyContinue).Source
        if ($first -and $first -ne $exe) { Write-Host "Careful: another $name comes first on your PATH: $first" }
        $link = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path ([Environment]::GetFolderPath('Programs')) 'studio kit.lnk'))
        $link.TargetPath = $exe
        $link.Save()
        Write-Host 'Open it:  "studio kit" in the Start menu, or: kit window' 
    } finally { Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue }
}
