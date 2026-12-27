#!/usr/bin/env pwsh
<#
.SYNOPSIS
    Shows the DC-10 and the flight manuals to everyone, and moves Infinity
    Manager to stable. Nothing goes on sale.

.DESCRIPTION
    In order, stopping at the first failure:

      1. Asks the CDN worker for its plan and shows it. Nothing changes if the
         plan has a problem.
      2. Asks you to type the confirmation phrase.
      3. Builds the stable Infinity Manager, without publishing it.
      4. Deploys the site to production (deploy.ps1), which also publishes
         the manual to the cockpit tablet.
      5. Runs the worker's "reveal" (POST /v1/admin/launch/dc10): the DC-10
         page goes public as "Coming soon", and the Flight Manual section
         opens with it. Drafts stay closed.
      6. Publishes the manager from step 3 to the stable channel. Every
         stable (v3) manager updates to it.
      7. Checks, signed out, what the public gets.

    Still closed afterwards: DC-10 prices, checkout and download, and the
    paint kit. The stable manager keeps the DC-10 to its owners and
    developers. To put it on sale later, use the manager's Developer ->
    Launch tab.

    Safe to run again: what is already done is left alone. The worker saves
    what it replaces, and this prints the backup's KV key.

    Needs the access token of an account with the developer permission, from
    INFINITY_ADMIN_TOKEN or typed at the prompt. To get one, sign in on the
    website, open the browser's developer tools, reload, and copy what follows
    "Bearer " in the Authorization header of the "catalog" request.

    The manager needs infinity-manager-official beside this repo, and what its
    scripts/release.ps1 needs (the updater signing key, wrangler login).

.PARAMETER DryRun
    Show the plan and change nothing.

.PARAMETER SkipDeploy
    Don't deploy the site. Only when production already runs this version: an
    older one shows prices and cart buttons on the DC-10 page.

.PARAMETER SkipManager
    Leave the manager's stable channel alone.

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
    [switch]$SkipManager,
    [string]$Env
)

$ErrorActionPreference = "Stop"

$Worker = "https://manager.infinity-simulations.com/v1"
$Phrase = "SHOW DC-10"
$Root = Split-Path -Parent $PSScriptRoot
$ManagerRepo = Join-Path (Split-Path -Parent $Root) "infinity-manager-official"

function Write-Step($msg)
{ Write-Host "`n==> $msg" -ForegroundColor Cyan
}
function Write-Ok($msg)
{ Write-Host "    $msg" -ForegroundColor Green
}
function Write-Warn($msg)
{ Write-Host "    $msg" -ForegroundColor Yellow
}

# Calls the launch action's reveal. A plan with problems comes back as a
# report too.
function Invoke-Reveal($body)
{
    $body.stage = "reveal"
    $status = 0
    $report = Invoke-RestMethod "$Worker/admin/launch/dc10" -Method Post `
        -Authentication Bearer -Token $Token `
        -ContentType "application/json" -Body ($body | ConvertTo-Json) `
        -SkipHttpErrorCheck -StatusCodeVariable status
    if ($status -in 401, 403)
    { throw "The worker refused the token (HTTP $status). It may have expired, or the account isn't a developer. Get a new one and run this again."
    }
    if ($null -eq $report.steps)
    { throw "The launch action answered HTTP ${status}: $($report | ConvertTo-Json -Compress -Depth 5)"
    }
    # An older worker ignores the stage and would plan a full release.
    if ($report.stage -ne "reveal")
    { throw "The worker doesn't know ""reveal"" yet. Deploy infinity-cdn-worker (pnpm run deploy) first. Nothing was changed."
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

# The version the manager's stable channel serves.
function Get-StableManager
{
    $now = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
    (Invoke-RestMethod "$Worker/updater/stable/windows-x86_64/0.0.0?t=$now").version
}

# What of this a signed-out visitor doesn't get yet; empty when all is well.
function Get-PublicProblems
{
    $now = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
    $site = Invoke-RestMethod "$Worker/website/catalog?t=$now"
    $dc10 = $site.products | Where-Object slug -eq "dc-10"
    if (-not $dc10.storefront)
    { "the DC-10 page isn't public"
    }
    # Closed, unless the DC-10 was already released for sale.
    if ($dc10.comingSoon -and $dc10.store)
    { "the DC-10's prices are public"
    }
    if ($ManagerVersion -and (Get-StableManager) -ne $ManagerVersion)
    { "the stable manager isn't $ManagerVersion"
    }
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

Write-Step "Plan"
$plan = Invoke-Reveal @{ dryRun = $true }
Show-Report $plan
if ($plan.problems.Count -gt 0)
{ throw "The plan has problems. Nothing was changed."
}

$ManagerVersion = $null
$publishManager = $false
if ($SkipManager)
{ Write-Warn "Leaving the manager's stable channel alone."
} else
{
    $conf = Join-Path $ManagerRepo "apps/desktop/tauri.conf.json"
    if (-not (Test-Path $conf))
    { throw "No infinity-manager-official beside this repo. Nothing was changed."
    }
    $ManagerVersion = (Get-Content $conf -Raw | ConvertFrom-Json).version
    $current = Get-StableManager
    $publishManager = $current -ne $ManagerVersion
    if (-not $publishManager)
    { Write-Host "    [done] Manager on stable: $current" -ForegroundColor Green
    } elseif ([version]($current -replace '-.*') -gt [version]$ManagerVersion)
    { throw "Stable already serves manager $current, newer than this checkout's $ManagerVersion. Nothing was changed."
    } elseif (-not $env:TAURI_SIGNING_PRIVATE_KEY)
    { throw "TAURI_SIGNING_PRIVATE_KEY is not set, so the manager can't be built. Nothing was changed."
    } else
    { Write-Host "    [to do] Manager on stable: $current -> $ManagerVersion, for every stable user" -ForegroundColor Yellow
    }
}
if ($SkipDeploy)
{ Write-Warn "Not deploying the site. An older one shows prices and cart buttons on the DC-10 page."
} else
{
    Write-Host "    [to do] Site and cockpit manual: deploy this checkout" -ForegroundColor Yellow
    if (git -C $Root status --porcelain)
    { Write-Warn "The site has uncommitted changes, and they would be deployed."
    }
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

# Built before anything is public, so a failed build changes nothing. -Force:
# release.ps1 asks for it to put v4 on stable, which is the point here.
$release = Join-Path $ManagerRepo "scripts/release.ps1"
if ($publishManager)
{
    Write-Step "Building Infinity Manager $ManagerVersion"
    & $release -Channel stable -Version $ManagerVersion -NoPublish -Force
}

if (-not $SkipDeploy)
{
    $deploy = @{ Production = $true }
    if ($Env)
    { $deploy.Env = $Env
    }
    & (Join-Path $PSScriptRoot "deploy.ps1") @deploy
}

Write-Step "Showing the DC-10 and the manuals"
$result = Invoke-Reveal @{ confirm = $Phrase }
Show-Report $result
if ($result.backupKey)
{ Write-Ok "Previous values saved in KV: $($result.backupKey)"
}
if ($result.problems.Count -gt 0)
{ throw "The worker refused. The DC-10 is not public and the manager is not on stable."
}

if ($publishManager)
{
    Write-Step "Publishing Infinity Manager $ManagerVersion to stable"
    & $release -Channel stable -Version $ManagerVersion -SkipBuild -Force
}

# Cloudflare KV can take a minute or so to show a write everywhere.
Write-Step "Checking what the public sees"
$deadline = (Get-Date).AddMinutes(5)
while ($problems = @(Get-PublicProblems))
{
    if ((Get-Date) -gt $deadline)
    { throw "Done, but after 5 minutes the public still doesn't get it: $($problems -join '; ')."
    }
    Start-Sleep -Seconds 10
}
Write-Ok "The DC-10 page and the flight manuals are public. Nothing went on sale."
