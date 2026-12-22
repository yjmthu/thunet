<#
.SYNOPSIS
  Submit the generated winget manifests to microsoft/winget-pkgs.

.DESCRIPTION
  Creates a branch on the fork of microsoft/winget-pkgs, commits the three
  manifest files under manifests/<letter>/<Publisher>/<Package>/<version>/,
  opens the pull request and posts the CLA agreement comment.

  The branch starts from the fork's current master without syncing the fork
  first. Upstream commits touch .github/workflows, and GitHub refuses to move
  the fork's master (or create a ref at upstream's commit) without the
  `workflow` scope, which the submission token does not have. A branch that
  only adds manifest files needs no such scope, and the pull request still
  shows only those files.

.PARAMETER ManifestDir
  Directory holding the three YAML files, usually dist/winget.

.PARAMETER ForkOwner
  Owner of the fork of microsoft/winget-pkgs; defaults to
  $env:GITHUB_REPOSITORY_OWNER.

.PARAMETER TokenEnv
  Environment variable holding the GitHub token; defaults to WINGET_TOKEN.
#>
param(
  [string]$ManifestDir = "dist/winget",
  [string]$ForkOwner = $env:GITHUB_REPOSITORY_OWNER,
  [string]$TokenEnv = "WINGET_TOKEN"
)

$ErrorActionPreference = "Stop"

$token = [Environment]::GetEnvironmentVariable($TokenEnv)
if ([string]::IsNullOrWhiteSpace($token)) {
  throw "$TokenEnv is not set"
}
if (-not $ForkOwner) {
  throw "ForkOwner is empty; pass -ForkOwner or set GITHUB_REPOSITORY_OWNER"
}

$root = Split-Path -Parent $PSScriptRoot
if (-not [IO.Path]::IsPathRooted($ManifestDir)) {
  $ManifestDir = Join-Path $root $ManifestDir
}
$files = @(Get-ChildItem -LiteralPath $ManifestDir -File |
  Where-Object { $_.Extension -in ".yaml", ".yml" })
if ($files.Count -eq 0) {
  throw "no manifest YAML files in $ManifestDir"
}

# The version manifest carries the identifier and version the other manifests
# and the repository path are built from.
$versionFile = $files | Where-Object {
  (Get-Content -LiteralPath $_.FullName -Raw) -match '(?m)^ManifestType:\s*version\s*$'
} | Select-Object -First 1
if (-not $versionFile) {
  throw "no version manifest in $ManifestDir"
}
$versionText = Get-Content -LiteralPath $versionFile.FullName -Raw
$idMatch = [regex]::Match($versionText, '(?m)^PackageIdentifier:\s*(\S+)\s*$')
$verMatch = [regex]::Match($versionText, '(?m)^PackageVersion:\s*(\S+)\s*$')
if (-not $idMatch.Success -or -not $verMatch.Success) {
  throw "cannot read PackageIdentifier/PackageVersion from $($versionFile.Name)"
}
$identifier = $idMatch.Groups[1].Value
$version = $verMatch.Groups[1].Value
$parts = $identifier.Split(".")
if ($parts.Count -ne 2) {
  throw "PackageIdentifier $identifier is not Publisher.Name"
}
$publisher = $parts[0]
$package = $parts[1]
$manifestPath = "manifests/$($publisher.Substring(0, 1).ToLowerInvariant())/$publisher/$package/$version"
$branch = "winget-$($package.ToLowerInvariant())-$version"

$api = "https://api.github.com"
$headers = @{
  Authorization = "Bearer $token"
  Accept = "application/vnd.github+json"
  "X-GitHub-Api-Version" = "2022-11-28"
  "User-Agent" = "thunet-winget-submit"
}

function Invoke-GitHub {
  param(
    [Parameter(Mandatory = $true)][string]$Method,
    [Parameter(Mandatory = $true)][string]$Path,
    $Body = $null,
    [switch]$AllowNotFound
  )
  $request = @{
    Method = $Method
    Uri = "$api$Path"
    Headers = $headers
    ErrorAction = "Stop"
  }
  if ($null -ne $Body) {
    $request.ContentType = "application/json"
    $request.Body = ($Body | ConvertTo-Json -Depth 10 -Compress)
  }
  try {
    return Invoke-RestMethod @request
  }
  catch {
    $status = 0
    if ($_.Exception.Response) {
      $status = [int]$_.Exception.Response.StatusCode
    }
    if ($AllowNotFound -and $status -eq 404) {
      return $null
    }
    throw
  }
}

$upstream = Invoke-GitHub -Method GET -Path "/repos/microsoft/winget-pkgs"
$fork = Invoke-GitHub -Method GET -Path "/repos/$ForkOwner/winget-pkgs" -AllowNotFound
if ($null -eq $fork) {
  throw "fork $ForkOwner/winget-pkgs not found; fork microsoft/winget-pkgs on GitHub first"
}

$baseBranch = $fork.default_branch
$baseRef = Invoke-GitHub -Method GET -Path "/repos/$ForkOwner/winget-pkgs/git/ref/heads/$baseBranch"
$baseSha = $baseRef.object.sha
$baseCommit = Invoke-GitHub -Method GET -Path "/repos/$ForkOwner/winget-pkgs/git/commits/$baseSha"

# A retry replaces its own branch; the old pull request, if any, has to be
# closed or merged by hand before the new one can be opened.
$stale = Invoke-GitHub -Method GET -Path "/repos/$ForkOwner/winget-pkgs/git/ref/heads/$branch" -AllowNotFound
if ($null -ne $stale) {
  Invoke-GitHub -Method DELETE -Path "/repos/$ForkOwner/winget-pkgs/git/refs/heads/$branch" | Out-Null
}

$entries = @()
foreach ($file in $files) {
  $blob = Invoke-GitHub -Method POST -Path "/repos/$ForkOwner/winget-pkgs/git/blobs" -Body @{
    content = [Convert]::ToBase64String([IO.File]::ReadAllBytes($file.FullName))
    encoding = "base64"
  }
  $entries += @{
    path = "$manifestPath/$($file.Name)"
    mode = "100644"
    type = "blob"
    sha = $blob.sha
  }
}
$tree = Invoke-GitHub -Method POST -Path "/repos/$ForkOwner/winget-pkgs/git/trees" -Body @{
  base_tree = $baseCommit.tree.sha
  tree = @($entries)
}
$commit = Invoke-GitHub -Method POST -Path "/repos/$ForkOwner/winget-pkgs/git/commits" -Body @{
  message = "Add $identifier version $version"
  tree = $tree.sha
  parents = @($baseSha)
}
Invoke-GitHub -Method POST -Path "/repos/$ForkOwner/winget-pkgs/git/refs" -Body @{
  ref = "refs/heads/$branch"
  sha = $commit.sha
} | Out-Null

$pr = Invoke-GitHub -Method POST -Path "/repos/microsoft/winget-pkgs/pulls" -Body @{
  title = "New package: $identifier version $version"
  head = "${ForkOwner}:$branch"
  base = $upstream.default_branch
  body = "Manifests generated by the thunet release workflow."
}
Invoke-GitHub -Method POST -Path "/repos/microsoft/winget-pkgs/issues/$($pr.number)/comments" -Body @{
  body = "@microsoft/github-policy-service agree"
} | Out-Null
Write-Host "winget PR: $($pr.html_url)"
