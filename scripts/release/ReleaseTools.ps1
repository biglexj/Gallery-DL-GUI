# ==============================================================================
# ReleaseTools.ps1 - Gallery-DL-GUI
# Ecosistema Biglex
# ==============================================================================

Set-StrictMode -Version Latest

function Invoke-Checked {
    param(
        [Parameter(Mandatory)] [string]$Executable,
        [Parameter(Mandatory)] [AllowEmptyString()] [string[]]$ArgumentList
    )

    & $Executable @ArgumentList
    if ($LASTEXITCODE -ne 0) {
        throw "El comando '$Executable' terminó con código de error $LASTEXITCODE."
    }
}

function Get-WindowsSdkTool {
    param([Parameter(Mandatory)] [string]$Name)

    $sdkRoot = "C:\Program Files (x86)\Windows Kits\10\bin"
    if (-not (Test-Path -LiteralPath $sdkRoot)) {
        throw "No se encontró el directorio base de Windows Kits en '$sdkRoot'."
    }

    $sdk = Get-ChildItem -LiteralPath $sdkRoot -Directory |
        Where-Object Name -Match '^10\.' |
        Sort-Object { [version]$_.Name } -Descending |
        Select-Object -First 1
    if (-not $sdk) {
        throw "No se encontró ningún SDK de Windows instalado en '$sdkRoot'."
    }

    $tool = Join-Path $sdk.FullName "x64\$Name"
    if (-not (Test-Path -LiteralPath $tool)) {
        throw "No se encontró la herramienta '$Name' en Windows SDK ('$tool')."
    }
    return $tool
}

function Assert-SemanticVersion {
    param([Parameter(Mandatory)] [string]$Version)

    if ($Version -notmatch '^(\d+)\.(\d+)\.(\d+)$') {
        throw "La versión '$Version' no cumple el formato semántico estricto mayor.menor.parche (ej. 1.0.0 o 2.0.0)."
    }
}

function Assert-AppVersionConstant {
    # La version mostrada en Acerca de/Ajustes y en el endpoint /status sale de
    # APP_VERSION (src\features\downloads\models.rs). Si se desincroniza de
    # Cargo.toml, el binario anunciara una version distinta de la empaquetada.
    param(
        [Parameter(Mandatory)] [string]$Root,
        [Parameter(Mandatory)] [string]$Version
    )

    $rustModels = Join-Path $Root "src\features\downloads\models.rs"
    if (-not (Test-Path -LiteralPath $rustModels)) {
        throw "No se encontró el archivo de modelos con APP_VERSION: $rustModels"
    }

    $content = Get-Content -LiteralPath $rustModels -Raw -Encoding UTF8
    $match = [regex]::Match($content, 'pub\s+const\s+APP_VERSION\s*:\s*&str\s*=\s*"(\d+\.\d+\.\d+)"')
    if (-not $match.Success) {
        throw "No se pudo leer 'pub const APP_VERSION' en $rustModels."
    }

    $declared = $match.Groups[1].Value
    if ($declared -ne $Version) {
        throw ("La versión de la app que se muestra en pantalla (APP_VERSION = '$declared' en models.rs) " +
               "no coincide con la versión que se empaqueta ('$Version'). " +
               "Actualiza src\\features\\downloads\\models.rs antes de entregar.")
    }
}

function Assert-PublishPreflight {
    param(
        [Parameter(Mandatory)] [string]$Root,
        [Parameter(Mandatory)] [string]$Repository,
        [Parameter(Mandatory)] [string]$Tag
    )

    Push-Location $Root
    try {
        $branch = (& git branch --show-current).Trim()
        if ($LASTEXITCODE -ne 0 -or $branch -ne "main") {
            throw "La publicación oficial exige estar en la rama 'main' (rama actual: '$branch')."
        }

        $origin = (& git remote get-url origin).Trim()
        if ($LASTEXITCODE -ne 0 -or $origin -notmatch "github\.com[/:]$([regex]::Escape($Repository))(\.git)?$") {
            throw "El remoto origin ('$origin') no corresponde al repositorio esperado '${Repository}'."
        }

        Invoke-Checked git @("fetch", "origin", "main", "--tags")
        if ((& git rev-parse HEAD).Trim() -ne (& git rev-parse origin/main).Trim()) {
            throw "La rama 'main' local no está sincronizada con 'origin/main'. Realiza git pull/push antes de publicar."
        }

        Invoke-Checked gh @("auth", "status")

        $oldPreference = $ErrorActionPreference
        $ErrorActionPreference = "SilentlyContinue"

        & git rev-parse --quiet --verify "refs/tags/$Tag" *> $null
        $tagExists = ($LASTEXITCODE -eq 0)

        & gh release view $Tag --repo $Repository *> $null
        $releaseExists = ($LASTEXITCODE -eq 0)

        $ErrorActionPreference = $oldPreference

        if ($tagExists) {
            throw "El tag '$Tag' ya existe local o remotamente."
        }
        if ($releaseExists) {
            throw "El GitHub Release '$Tag' ya existe en '${Repository}'."
        }
    } finally {
        Pop-Location
    }
}

function Assert-SignedArtifact {
    param(
        [Parameter(Mandatory)] [string]$Path,
        [Parameter(Mandatory)] [string]$Publisher
    )

    $subject = $null
    try {
        if (-not (Get-Command Get-AuthenticodeSignature -ErrorAction SilentlyContinue)) {
            $securityModule = Join-Path $PSHOME "Modules\Microsoft.PowerShell.Security"
            if (Test-Path -LiteralPath $securityModule) {
                Import-Module $securityModule -ErrorAction SilentlyContinue
            } else {
                Import-Module Microsoft.PowerShell.Security -ErrorAction SilentlyContinue
            }
        }
        $signature = Get-AuthenticodeSignature -LiteralPath $Path -ErrorAction Stop
        if ($signature.SignerCertificate) {
            $subject = $signature.SignerCertificate.Subject
        }
    } catch {
        try {
            $cert = New-Object System.Security.Cryptography.X509Certificates.X509Certificate2 (
                [System.Security.Cryptography.X509Certificates.X509Certificate]::CreateFromSignedFile($Path)
            )
            $subject = $cert.Subject
        } catch {
            $subject = $null
        }
    }

    if ($subject -ne $Publisher) {
        throw "La firma digital de '$Path' no es válida o no corresponde al firmante esperado '$Publisher'."
    }
}
