#!/usr/bin/env pwsh
<#
.SYNOPSIS
    Release day: makes the DC-10 and the flight manuals public.

.DESCRIPTION
    In order, stopping at the first failure:

      1. Asks the CDN worker for its release plan and shows it. Nothing
         changes if the plan has a problem.
      2. Asks you to type the confirmation phrase.
      3. Deploys the site to production (deploy.ps1), which also publishes
         the manual to the cockpit tablet.
      4. Runs the worker's release action (POST /v1/admin/launch/dc10): the
         beta DC-10 goes to the stable channel, free, and the DC-10
         family goes on sale. The plan in step 1 is exactly what it does.
      5. Checks, signed out, that the DC-10 is public.

    The site opens the Flight Manual section when the DC-10 goes on the
    storefront, so step 4 opens the manuals too. Drafts stay closed.

    Not included: Infinity Manager. Publish a stable build that shows the
    DC-10 family first (infinity-manager-official/scripts/release.ps1).

    Safe to run again: what is already released is left alone. The worker
    saves what it replaces, and this prints the backup's KV key.

    Needs the access token of an account with the developer permission, from
    INFINITY_ADMIN_TOKEN or typed at the prompt. To get one, sign in on the
    website, open the browser's developer tools, reload, and copy what follows
    "Bearer " in the Authorization header of the "catalog" request.

.PARAMETER DryRun
    Show the plan and change nothing.

.PARAMETER SkipDeploy
    Don't deploy the site. Only when production already runs this version:
    an older one doesn't open the manuals.

.PARAMETER Env
    kivro environment for the deploy, as in deploy.ps1.

.EXAMPLE
    ./scripts/release-dc10.ps1 -DryRun
    ./scripts/release-dc10.ps1
#>
[CmdletBinding()]
param(
    [switch]$DryRun,
    [switch]$SkipDeploy,
    [string]$Env
)

$ErrorActionPreference = "Stop"

$Worker = "https://manager.infinity-simulations.com/v1"
$Phrase = "RELEASE DC-10"
$Root = Split-Path -Parent $PSScriptRoot

function Write-Step($msg)
{ Write-Host "`n==> $msg" -ForegroundColor Cyan
}
function Write-Ok($msg)
{ Write-Host "    $msg" -ForegroundColor Green
}
function Write-Warn($msg)
{ Write-Host "    $msg" -ForegroundColor Yellow
}

# Calls the release action. A plan with problems comes back as a report too.
function Invoke-Launch($body)
{
    $status = 0
    $report = Invoke-RestMethod "$Worker/admin/launch/dc10" -Method Post `
        -Authentication Bearer -Token $Token `
        -ContentType "application/json" -Body ($body | ConvertTo-Json) `
        -SkipHttpErrorCheck -StatusCodeVariable status
    if ($status -in 401, 403)
    { throw "The worker refused the token (HTTP $status). It may have expired, or the account isn't a developer. Get a new one and run this again."
    }
    if ($null -eq $report.steps)
    { throw "The release action answered HTTP ${status}: $($report | ConvertTo-Json -Compress -Depth 5)"
    }
    $report
}

function Show-Report($report)
{
    foreach ($step in $report.steps)
    {
        $mark = if ($step.done) { "done" } else { "to do" }
        $color = if ($step.done) { "Green" } else { "Yellow" }
        Write-Host "    [$mark] $($step.label): $($step.detail)" -ForegroundColor $color
    }
    foreach ($problem in $report.problems)
    { Write-Host "    PROBLEM: $problem" -ForegroundColor Red
    }
}

# What a signed-out visitor gets.
function Test-Public
{
    $now = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
    $site = Invoke-RestMethod "$Worker/website/catalog?t=$now"
    $dc10 = $site.products | Where-Object slug -eq "dc-10"
    $stable = Invoke-RestMethod "$Worker/catalog/stable?t=$now"
    $aircraft = $stable.products | Where-Object id -eq "aerodynamics-dc10"
    $site.storePublic -and $dc10.storefront -and $aircraft -and -not $aircraft.comingSoon
}

$typed = if ($env:INFINITY_ADMIN_TOKEN)
{ ConvertTo-SecureString $env:INFINITY_ADMIN_TOKEN.Trim() -AsPlainText -Force
} else
{ Read-Host "Developer access token" -AsSecureString
}
if ($typed.Length -eq 0)
{ throw "No access token."
}
$Token = $typed

Write-Step "Release plan"
$plan = Invoke-Launch @{ dryRun = $true }
Show-Report $plan
if ($plan.problems.Count -gt 0)
{ throw "The plan has problems. Nothing was changed."
}
Write-Warn "Infinity Manager isn't part of this. Is a stable build that shows the DC-10 family out?"
$kit = Invoke-RestMethod "$Worker/paintkit/aerodynamics-dc10" -Authentication Bearer -Token $Token -SkipHttpErrorCheck
if ($kit.kit)
{ Write-Ok "Paint kit $($kit.kit.version) goes public too."
} else
{ Write-Warn "The paint kit has no download yet; its page will say ""coming soon""."
}
if (-not $SkipDeploy -and (git -C $Root status --porcelain))
{ Write-Warn "The site has uncommitted changes, and they would be deployed."
}
if ($SkipDeploy)
{ Write-Warn "Not deploying the site. The manuals only open if production already runs this version."
}

if ($DryRun)
{
    Write-Ok "Dry run: nothing was changed."
    return
}

Write-Host ""
if ((Read-Host "This is public and immediate. Type ""$Phrase"" to go ahead") -cne $Phrase)
{ throw "Not confirmed. Nothing was changed."
}

if (-not $SkipDeploy)
{
    $deploy = @{ Production = $true }
    if ($Env)
    { $deploy.Env = $Env
    }
    & (Join-Path $PSScriptRoot "deploy.ps1") @deploy
}

Write-Step "Releasing the DC-10"
$result = Invoke-Launch @{ confirm = $Phrase }
Show-Report $result
if ($result.backupKey)
{ Write-Ok "Previous values saved in KV: $($result.backupKey)"
}
if ($result.problems.Count -gt 0)
{ throw "The worker refused the release. The site is deployed, but the DC-10 is not public."
}

# Cloudflare KV can take a minute or so to show a write everywhere.
Write-Step "Checking what the public sees"
$deadline = (Get-Date).AddMinutes(5)
while (-not (Test-Public))
{
    if ((Get-Date) -gt $deadline)
    { throw "Released, but the public catalogs don't show it after 5 minutes. Check the site signed out."
    }
    Start-Sleep -Seconds 10
}
Write-Ok "The DC-10 is public, and the flight manuals with it."
