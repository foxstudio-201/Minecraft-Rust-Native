$ErrorActionPreference='Stop';$dir=$PSScriptRoot;$wait=Get-Process -Id 0 -EA SilentlyContinue;# Wait via mutex already handled by retirement script; avoid duplicate initial deletion.
& pwsh -NoProfile -File "$dir\Watch-PublishedQAPictures.ps1"
