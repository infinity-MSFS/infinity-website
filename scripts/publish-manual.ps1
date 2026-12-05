#!/usr/bin/env pwsh
<#
.SYNOPSIS
    Builds the flight manual's PDFs and puts them where the aircraft get them.

.DESCRIPTION
    The manual in the DC-10's, KC-10's and MD-10's tablet comes from our CDN,
    not from the aircraft's package, so a new one reaches everybody without an
    aircraft update: the tablet asks the CDN worker which version is current,
    and Infinity Manager downloads it.

    Run this after changing a manual (its JSON in public/manual-data or its
    pictures in public/manual-assets) or how its PDF is made. deploy.ps1 runs
    it on every production deploy. An aircraft whose manual hasn't changed is
    left alone, so it's safe to run at any time.

    Needs a wrangler login that can write the infinity-products bucket. One
    that can see several Cloudflare accounts also needs CLOUDFLARE_ACCOUNT_ID.

.PARAMETER Manual
    The manual's id, its file name in public/manual-data.

.PARAMETER BuildOnly
    Build the PDFs into target/manuals and upload nothing.

.EXAMPLE
    ./scripts/publish-manual.ps1
    ./scripts/publish-manual.ps1 -BuildOnly
#>
[CmdletBinding()]
param(
    [string]$Manual = "dc10",
    [switch]$BuildOnly
)

$ErrorActionPreference = "Stop"

$Bucket = "infinity-products/efb-docs/manuals"
$Worker = "https://manager.infinity-simulations.com/v1/efb"
$Root = Split-Path -Parent $PSScriptRoot
$Out = Join-Path $Root "target/manuals"

function Write-Step($msg)
{ Write-Host "`n==> $msg" -ForegroundColor Cyan
}
function Write-Ok($msg)
{ Write-Host "    $msg" -ForegroundColor Green
}

# The version the aircraft get now, or $null before the first.
function Get-LiveId($aircraft)
{
    $url = "$Worker/manual/${aircraft}?t=$([DateTimeOffset]::UtcNow.ToUnixTimeSeconds())"
    $response = Invoke-WebRequest $url -SkipHttpErrorCheck
    if ($response.StatusCode -eq 404)
    { return $null
    }
    if ($response.StatusCode -ne 200)
    { throw "$url answered HTTP $($response.StatusCode)."
    }
    ($response.Content | ConvertFrom-Json).id
}

function Send-File($path, $name, $type)
{
    & $Npx --yes wrangler@latest r2 object put "$Bucket/$name" --file $path --content-type $type --remote
    if ($LASTEXITCODE -ne 0)
    { throw "Uploading $name failed."
    }
}

Push-Location $Root
$unset = @()
try
{
    $Npx = if ($env:OS -eq "Windows_NT")
    { "npx.cmd"
    } else
    { "npx"
    }

    # The date printed in the manual is the content's, not today's. Otherwise
    # every run would make a new version that everybody downloads again.
    $content = "public/manual-data/$Manual.json", "public/manual-assets/$Manual"
    $date = Get-Date
    if (-not (git status --porcelain -- $content))
    { $date = [DateTime]::Parse((git log -1 --format=%cs -- $content))
    }
    $date = $date.ToString("d MMMM yyyy", [cultureinfo]::InvariantCulture)

    Write-Step "Building the $Manual manual ($date)"
    if (Test-Path $Out)
    { Remove-Item $Out -Recurse -Force
    }
    New-Item $Out -ItemType Directory | Out-Null
    # The crate doesn't compile without the site's settings. These PDFs use
    # none of them.
    foreach ($name in "SUPPORT_API_URL", "AUTH0_DOMAIN", "AUTH0_CLIENT_ID", "AUTH0_AUDIENCE")
    {
        if (-not (Test-Path "env:$name"))
        {
            Set-Item "env:$name" "unused"
            $unset += $name
        }
    }
    & cargo run --quiet --profile export -- $Manual $date $Out
    if ($LASTEXITCODE -ne 0)
    { throw "Building the manual failed."
    }
    if ($BuildOnly)
    {
        Write-Ok "In $Out"
        return
    }

    Write-Step "Checking what the aircraft have now"
    $changed = @()
    foreach ($file in Get-ChildItem $Out -Filter "*.json")
    {
        $about = Get-Content $file -Raw | ConvertFrom-Json
        if ((Get-LiveId $file.BaseName) -eq $about.id)
        { Write-Ok "$($about.aircraft): up to date"
        } else
        {
            Write-Ok "$($about.aircraft): new version"
            $changed += @{ Aircraft = $file.BaseName; File = $file.FullName; About = $about }
        }
    }

    # Each PDF goes up before the file that sends aircraft to it.
    foreach ($new in $changed)
    {
        $id = $new.About.id
        Write-Step "Uploading the $($new.About.aircraft) manual"
        Send-File (Join-Path $Out "$id.pdf") "$id.pdf" "application/pdf"
        Send-File $new.File "$($new.Aircraft).json" "application/json"

        if ((Get-LiveId $new.Aircraft) -ne $id)
        { throw "The worker doesn't offer $id. Is its /v1/efb/manual route deployed?"
        }
        $got = (Invoke-WebRequest "$Worker/doc/$id").RawContentLength
        if ($got -ne $new.About.bytes)
        { throw "$id came back as $got bytes instead of $($new.About.bytes)."
        }
        Write-Ok "Live: $id, $([math]::Round($got / 1MB, 1)) MB"
    }
} finally
{
    $unset | ForEach-Object { Remove-Item "env:$_" }
    Pop-Location
}
