[CmdletBinding()]
param(
    [string]$RootPath = (Join-Path $PSScriptRoot '..'),
    [ValidateRange(1, 1000)][int]$Top = 20
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath $RootPath).Path
$extensions = @('.c', '.cpp', '.css', '.html', '.js', '.json', '.jsx', '.ps1', '.rs', '.toml', '.ts', '.tsx', '.vue', '.yml', '.yaml', '.cmd')
$excludedDirectories = @('.git', '.tools', 'dist', 'gen', 'node_modules', 'target')
$files = Get-ChildItem -LiteralPath $root -File -Recurse -Force | Where-Object {
    $_.Extension.ToLowerInvariant() -in $extensions -and
    ($_.FullName.Substring($root.Length).TrimStart('\') -split '[\\/]') -notcontains 'doc' -and
    -not (($_.FullName.Substring($root.Length).TrimStart('\') -split '[\\/]') | Where-Object { $_ -in $excludedDirectories })
}

$fileRows = foreach ($file in $files) {
    $relative = $file.FullName.Substring($root.Length).TrimStart('\')
    $lineCount = [IO.File]::ReadAllLines($file.FullName).Length
    [pscustomobject]@{ File = $relative; Directory = (Split-Path -Parent $relative); Lines = $lineCount }
}

Write-Host "Files by lines (top $Top):"
$fileRows | Sort-Object -Property @{ Expression = 'Lines'; Descending = $true }, File | Select-Object -First $Top | Format-Table -AutoSize
