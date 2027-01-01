#requires -Version 7.0
param([Parameter(Mandatory)][string]$FilePath)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if (-not $IsWindows) { throw 'Authenticode signing requires Windows.' }

$thumbprint = ($env:NEXUS_SIGN_CERT_SHA1 -replace '\s', '')
if ($thumbprint -notmatch '^[0-9A-Fa-f]{40}$') {
    throw 'Set NEXUS_SIGN_CERT_SHA1 to the certificate thumbprint in CurrentUser\My.'
}
if ($env:NEXUS_TIMESTAMP_URL -notmatch '^https?://') {
    throw 'Set NEXUS_TIMESTAMP_URL to the RFC 3161 endpoint provided by your certificate issuer.'
}
$certificate = Get-Item -LiteralPath "Cert:\CurrentUser\My\$thumbprint"
if (-not $certificate.HasPrivateKey) { throw 'The signing certificate has no accessible private key.' }
$tool = $env:NEXUS_SIGNTOOL
if (-not $tool) { $tool = (Get-Command signtool.exe -ErrorAction Stop).Source }
$file = (Resolve-Path -LiteralPath $FilePath).Path

& $tool sign /s My /sha1 $thumbprint /fd SHA256 /tr $env:NEXUS_TIMESTAMP_URL /td SHA256 /d 'Nexus FM' $file
if ($LASTEXITCODE -ne 0) { throw "Signing or timestamping failed: $file" }
& $tool verify /pa /all /v $file
if ($LASTEXITCODE -ne 0) { throw "Signature verification failed: $file" }
