import re
from dataclasses import dataclass
from enum import Enum


class Verdict(Enum):
    BLOCK = "bloqueado"
    REVIEW = "revisão humana"


@dataclass(frozen=True)
class Rule:
    verdict: Verdict
    reason: str
    pattern: re.Pattern
    workflows_only: bool = False
    in_documents: bool = False
    allowed_in: str = ""


def rule(verdict, reason, pattern, workflows_only=False):
    return Rule(verdict, reason, re.compile(pattern), workflows_only, verdict is Verdict.BLOCK)


def mention(verdict, reason, pattern):
    return Rule(verdict, reason, re.compile(pattern))


BLOCK = Verdict.BLOCK
REVIEW = Verdict.REVIEW

CONTENT_RULES = (
    rule(BLOCK, "chave privada no código", r"-----BEGIN [A-Z ]*PRIVATE KEY-----"),
    mention(BLOCK, "acesso a credenciais do usuário",
         r"\.ssh/|\.gnupg|/etc/shadow|/etc/gshadow|\.netrc|\.aws/credentials|\.docker/config\.json"
         r"|\.mozilla/firefox|\.config/(google-chrome|chromium|BraveSoftware|vivaldi)"),
    rule(BLOCK, "download executado direto no shell", r"\b(curl|wget)\b[^|\n]*\|\s*(sudo\s+)?(ba|z|da)?sh\b"),
    rule(BLOCK, "conteúdo codificado que não pode ser auditado", r"[A-Za-z0-9+/]{200,}={0,2}|(\\x[0-9a-fA-F]{2}){16,}"),
    mention(BLOCK, "telemetria de terceiros",
         r"google-analytics\.com|googletagmanager\.com|sentry\.io|segment\.(io|com)|mixpanel\.com"
         r"|amplitude\.com|posthog\.com|hotjar\.com|datadoghq\.com"),
    rule(BLOCK, "verificação TLS desativada",
         r"danger_accept_invalid_(certs|hostnames)|curl\b[^\n]*(\s-k\b|--insecure)|verify\s*=\s*False"),
    rule(BLOCK, "action sem SHA fixo", r"^\s*(-\s+)?uses:\s+(?!\./)[^@\s]+@(?![0-9a-f]{40}\b)", True),
    rule(BLOCK, "gate pode ser contornado", r"continue-on-error:\s*true|write-all", True),
    Rule(BLOCK, "pull_request_target fora da auditoria confiável", re.compile(r"pull_request_target"),
         True, True, ".github/workflows/security-audit.yml"),
    rule(REVIEW, "permissão de escrita no workflow", r"^\s*[a-z-]+:\s*write\b", True),
    rule(REVIEW, "comunicação externa",
         r"https?://|\b(TcpStream|TcpListener|UdpSocket|reqwest|ureq|hyper|isahc|surf)\b|\b(curl|wget)\b"),
    rule(REVIEW, "execução de comandos",
         r"Command::new|process::Command|subprocess\.|os\.system|os\.exec|\beval\b|\bsudo\b|\bpkexec\b"),
    rule(REVIEW, "código unsafe", r"\bunsafe\b"),
    rule(REVIEW, "recurso do sistema operacional",
         r"/dev/|\bchmod\b|\bsetuid\b|\bsetcap\b|\bsystemctl\b|\bpolkit\b|\budev\b|/etc/"),
    rule(REVIEW, "dados sensíveis do usuário",
         r"(?i)password|passwd|secret|token|keyring|credential|telemetr"),
)

SENSITIVE_PATHS = (
    re.compile(r"^\.github/"),
    re.compile(r"^ci/"),
    re.compile(r"^packaging/"),
    re.compile(r"(^|/)(Cargo\.toml|Cargo\.lock|build\.rs|deny\.toml|\.gitleaks\.toml|CLAUDE\.md)$"),
    re.compile(r"\.(service|socket|timer|rules|policy|install|desktop)$"),
)

SELF = (
    re.compile(r"^ci/security/"),
    re.compile(r"^ci/tests/test_security_[a-z_]+\.py$"),
)

DOCUMENTS = re.compile(r"\.(md|ftl|txt)$")
WORKFLOWS = re.compile(r"^\.github/workflows/")
GATES = {
    ".github/workflows/quality-gate.yml": ("needs: [standards, rust, security]",),
    ".github/workflows/security-audit.yml": ("pull_request_target", "python3 -P -m ci.security audit"),
}
