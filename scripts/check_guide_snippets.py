import argparse
import json
import os
import re
import socket
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

DEFAULT_FILES = ("13_", "21_", "23_", "24_", "DECISIONS.md")
NOTE_MARKERS = (
    "compiler compatibility",
    "compiler note",
    "current-core note",
    "target-profile",
    "target profile",
    "runtime extensions",
    "specification extension",
    "not compiler-core",
    "legacy",
    "historical",
    "design reference",
)
SOURCE_EXTENSIONS = (
    ("Result or ? operator", r"\bResult\s*<|\?\s*[,)]"),
    ("inclusive range", r"\.\.="),
    ("match or enum expression", r"(?m)^\s*match\s+\w+\s*$|=\s*match\b|\benum\s+\w+\s*\{"),
    ("default arguments", r"(?m)^\s*(?:pub\s+)?fn\s+\w+\([^)\n]*\w+\s*:\s*[^=\n]+="),
    ("generics", r"(?m)^\s*(?:pub\s+)?(?:fn|class|struct|record)\s+\w+\s*<|<T(?::|\s*[,>])"),
    ("impl blocks or traits", r"(?m)^\s*impl\b|^\s*trait\s+\w+"),
    ("try or finally cleanup", r"(?m)^\s*try\b|^\s*finally\b"),
    ("optional chaining", r"\?\."),
    ("method-style helper", r"\.\w+\s*\("),
    ("Set, range, or store namespace", r"\bSet\s*[.<]|\brange\s*\(|\b\w+Store\."),
    ("class method", r"(?m)^\s+fn\s+\w+\s*\([^)]*\)[^\n]*\n(?:\s+self\b)"),
    ("tuple", r":\s*\([^)\n]*,[^)\n]*\)|=\s*\([^)\n]*,[^)\n]*\)|\b[a-zA-Z_]\w*\.\d+\b"),
    ("record literal", r"\b[A-Z]\w*\s*\{[^}\n]*\w+\s*:"),
    ("if or match as expression", r"=\s*if\b|\breturn\s+if\b"),
    ("closure", r"\|\s*\w+\s*\|"),
)
KNOWN_FAILURES = (
    ("Result or ? operator", r"unsupported type 'Result'|unknown function 'Ok'|unknown function 'Err'|expected expression, found '\?'"),
    ("inclusive range", r"expected expression, found '='"),
    ("match or enum", r"expected '\{' after match value|expected enum variant in match arm|expected function declaration|expected expression, found 'match'"),
    ("named arguments or ?.", r"expected '\)' after arguments"),
    ("method-style helper", r"field access requires a record|record has no field named|expected expression, found '\)'"),
    ("Set, range, or store namespace", r"unknown variable 'Set'|unknown variable '\w*Store'|unknown function 'range'|unknown function 'list_\w+'|unexpected character '\|'"),
    ("class method", r"expected record field name"),
    ("tuple or type extension", r"unsupported type '|unsupported element type '|expected a supported type name|unknown enum '"),
    ("if or match expression", r"expected expression, found 'if'|expected expression, found 'pub'"),
    ("legacy v7 brace/public syntax", r"expected expression, found 'public'"),
    ("mixed numeric types", r"expression has type lx_|binary operand has type|floating-point literal has type|for range end has type|initializer has type|argument has type|string literal has type|ordered comparisons require numeric operands"),
    ("external module dependency", r"module '.*' was not provided"),
    ("runtime library helper", r"unknown function 'http_|unknown function 'db_|unknown function 'ws_|unknown function 'fs_"),
)
CODE_LANGUAGES = {"", "lumex", "lx"}
COMMAND_RE = re.compile(
    r"^(?:\$|ps>|>)?\s*(?:lumex|sdk|lumex-sdk|npm|npx|pnpm|yarn|cargo|cd|mkdir|git|python|node|curl|powershell|\./|\.\\)\b",
    re.IGNORECASE,
)
DECL_RE = re.compile(
    r"^(?:pub\s+)?(?:fn|fnx|class|struct|record|store|screen|ui|adaptive|module|import|contract|model|lx_enum|enum|quantum)\b"
)
CODE_MARK_RE = re.compile(
    r"\b(?:fn|class|let|var|const|store|ui|screen|adaptive|module|import|print|return|if|else|for|while|match|pub|enum|lx_enum|test)\b|[=()\[\]{}]"
)
TREE_MARK_RE = re.compile(r"[├└│]")
HEADING_RE = re.compile(r"^(#{1,6})\s+(.+?)\s*$", re.MULTILINE)


def parse_args():
    parser = argparse.ArgumentParser(
        description="Compile Lumex Programming Guide snippets through the SDK /api/compile endpoint."
    )
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--guide-dir", type=Path)
    parser.add_argument("--files", nargs="*", help="File prefixes or names. Defaults to canonical guide files.")
    parser.add_argument("--all", action="store_true", help="Check every Markdown file instead of DEFAULT_FILES.")
    parser.add_argument("--port", type=int, help="SDK server port. A free port is chosen when omitted.")
    parser.add_argument("--binary", type=Path, help="Path to lumex-sdk executable.")
    parser.add_argument("--no-start", action="store_true", help="Require an already running server.")
    parser.add_argument("--strict", action="store_true", help="Fail on covered compile failures too.")
    parser.add_argument("--show-covered", action="store_true", help="Print covered failure details.")
    parser.add_argument(
        "--audit-covered",
        action="store_true",
        help="Fail when a covered failure cannot be matched to a known extension.",
    )
    parser.add_argument("--max-details", type=int, default=20)
    parser.add_argument("--timeout", type=float, default=20.0)
    parser.add_argument("--json", action="store_true", help="Emit only a JSON report.")
    return parser.parse_args()


def request_json(url, payload=None, timeout=3.0):
    data = None
    headers = {}
    if payload is not None:
        data = json.dumps(payload).encode("utf-8")
        headers["Content-Type"] = "application/json"
    request = urllib.request.Request(url, data=data, headers=headers)
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return json.load(response)


def health(port, timeout=1.0):
    try:
        return request_json(f"http://127.0.0.1:{port}/api/health", timeout=timeout)
    except (OSError, ValueError, urllib.error.URLError):
        return None


def free_port():
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def find_binary(root, explicit):
    if explicit:
        return explicit
    candidates = (
        "sdk-rust/target/debug/lumex-sdk.exe",
        "sdk-rust/target/debug/lumex.exe",
        "sdk-rust/target/release/lumex-sdk.exe",
        "sdk-rust/target/release/lumex.exe",
        "sdk-rust/target/debug/lumex-sdk",
        "sdk-rust/target/debug/lumex",
        "sdk-rust/target/release/lumex-sdk",
        "sdk-rust/target/release/lumex",
    )
    for relative in candidates:
        path = root / relative
        if path.is_file():
            return path
    return None


def start_server(root, port, binary):
    if health(port):
        return None, port
    if binary is None:
        raise RuntimeError("no SDK server binary found; pass --binary or start the server yourself")
    log = tempfile.NamedTemporaryFile(prefix="lumex-guide-check-", suffix=".log", delete=False)
    env = os.environ.copy()
    env["LUMEX_PORT"] = str(port)
    flags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
    process = subprocess.Popen(
        [str(binary)],
        cwd=str(root / "sdk-rust"),
        env=env,
        stdout=log,
        stderr=subprocess.STDOUT,
        creationflags=flags,
    )
    deadline = time.time() + 20
    while time.time() < deadline:
        if process.poll() is not None:
            break
        if health(port):
            log.close()
            return process, port
        time.sleep(0.2)
    log.close()
    if process.poll() is None:
        process.terminate()
    raise RuntimeError(f"SDK server did not become healthy; log: {log.name}")


def guide_files(guide_dir, selected, include_all):
    all_files = sorted(guide_dir.glob("*.md"))
    if include_all:
        return all_files
    prefixes = tuple(selected or DEFAULT_FILES)
    return [path for path in all_files if any(path.name == p or path.name.startswith(p) for p in prefixes)]


def fenced_blocks(path):
    text = path.read_text(encoding="utf-8")
    pattern = re.compile(r"^```([^\n]*)\n(.*?)^```[ \t]*$", re.MULTILINE | re.DOTALL)
    for match in pattern.finditer(text):
        line = text.count("\n", 0, match.start()) + 1
        yield line, match.start(2), match.group(1).strip().lower(), match.group(2)


def headings(text):
    return [(m.start(), len(m.group(1)), m.group(2)) for m in HEADING_RE.finditer(text)]


def has_note_before(text, heading_list, position):
    lowered = text.lower()
    for index, (start, level, _title) in enumerate(heading_list):
        if start >= position:
            break
        end = len(text)
        for next_start, next_level, _next_title in heading_list[index + 1 :]:
            if next_level <= level:
                end = next_start
                break
        if end > position:
            window = lowered[start:position]
            if any(marker in window for marker in NOTE_MARKERS):
                return True
    return False


def first_code_line(text):
    for line in text.splitlines():
        stripped = line.strip()
        if stripped and not stripped.startswith("//"):
            return stripped
    return ""


def skip_reason(language, text):
    if language not in CODE_LANGUAGES:
        return f"language:{language or 'none'}"
    body = text.strip("\n")
    stripped = body.strip()
    if not stripped:
        return "empty"
    first_raw = next((line.strip() for line in stripped.splitlines() if line.strip()), "")
    if first_raw.startswith("//") and re.search(r"\b(?:wrong|incorrect|invalid|error)\b", first_raw, re.IGNORECASE):
        return "intentional-error"
    first = first_code_line(stripped)
    if TREE_MARK_RE.search(stripped):
        return "tree"
    if re.match(r"^[\w./-]+/$", first) and not CODE_MARK_RE.search(first):
        return "tree"
    if COMMAND_RE.match(first):
        return "shell"
    lines = [line.strip() for line in stripped.splitlines() if line.strip()]
    if lines and all(line.startswith("|") for line in lines):
        return "table"
    if first.startswith("[") and re.match(r"^\[[A-Za-z0-9_.-]+\]$", first):
        return "config"
    if sum(1 for line in lines if re.match(r"^[A-Za-z_][\w.-]*\s*=", line)) >= 2 and "fn " not in stripped:
        return "config"
    if re.search(r"\btest\s+fn\b|assert_equal\s*\(|assert\s*\(", stripped):
        return "test-fragment"
    if re.match(r"^(?:for\s+\w+\s+in\s+(?:start\.\.end|collection)|while\s+condition|if\s+condition)\b", first):
        return "metasyntax"
    if len(lines) == 1 and re.match(r"^(?:pub\s+)?(?:fn|class|struct|record|trait|interface)\b", first):
        return "declaration-fragment"
    if not CODE_MARK_RE.search(stripped):
        return "not-code"
    return None


def split_chunks(text):
    chunks = []
    current = []
    for line in text.splitlines():
        starts_top_level = bool(line) and not line[0].isspace()
        is_comment = line.lstrip().startswith("//")
        if starts_top_level and not is_comment:
            if current:
                chunks.append("\n".join(current).rstrip())
            current = [line]
        else:
            current.append(line)
    if current:
        chunks.append("\n".join(current).rstrip())
    return [chunk for chunk in chunks if chunk.strip()]


def chunk_kind(chunk):
    first = first_code_line(chunk)
    if not first:
        return "comment"
    return "decl" if DECL_RE.match(first) else "stmt"


def indent(text, spaces=4):
    prefix = " " * spaces
    return "\n".join(prefix + line if line.strip() else "" for line in text.splitlines())


def prepare_code(text):
    body = text.strip("\n")
    if re.search(r"\bfn\s+main\s*\(", body):
        return body.rstrip() + "\n"
    chunks = split_chunks(body)
    declarations = []
    statements = []
    for chunk in chunks:
        kind = chunk_kind(chunk)
        if kind == "decl":
            declarations.append(chunk)
        elif kind == "stmt":
            statements.append(chunk)
        else:
            if statements:
                statements.append(chunk)
            else:
                declarations.append(chunk)
    parts = []
    if declarations:
        parts.append("\n\n".join(declarations))
    if statements:
        parts.append("fn main()\n" + indent("\n\n".join(statements)) + "\n    return")
    elif declarations:
        parts.append("fn main()\n    return")
    else:
        parts.append("fn main()\n" + indent(body) + "\n    return")
    return "\n\n".join(parts).rstrip() + "\n"


def compile_code(port, code, timeout):
    payload = {"code": code, "target": "test", "modules": {}}
    try:
        return request_json(f"http://127.0.0.1:{port}/api/compile", payload, timeout=timeout)
    except urllib.error.HTTPError as error:
        body = error.read().decode("utf-8", "replace")
        return {"success": False, "diagnostics": [f"HTTP {error.code}: {body[:300]}"]}
    except (OSError, ValueError, urllib.error.URLError) as error:
        return {"success": False, "diagnostics": [f"request failed: {error}"]}


def file_declarations(text):
    names = set()
    for pattern in (
        r"(?m)^\s*(?:pub\s+)?fn\s+([A-Za-z_]\w*)",
        r"(?m)^\s*(?:pub\s+)?(?:class|struct|record|store|screen|ui|adaptive|enum|lx_enum)\s+([A-Za-z_]\w*)",
    ):
        names.update(re.findall(pattern, text))
    return names


def known_reason(code, diagnostics, declared):
    for name, pattern in SOURCE_EXTENSIONS:
        if re.search(pattern, code):
            return name
    joined = "\n".join(diagnostics)
    missing = re.findall(r"unknown (?:function|variable|enum) '([^']+)'", joined)
    if missing and all(name in declared for name in missing):
        return "isolated snippet reference"
    for name, pattern in KNOWN_FAILURES:
        if re.search(pattern, joined):
            return name
    return None


def diagnostic_text(diagnostics):
    text = []
    for diagnostic in diagnostics or []:
        if isinstance(diagnostic, dict):
            text.append(diagnostic.get("message") or json.dumps(diagnostic, ensure_ascii=False))
        else:
            text.append(str(diagnostic))
    return text[:3]


def main():
    args = parse_args()
    root = args.root.resolve()
    guide_dir = (args.guide_dir or root / "Lumex_Programming_Guide").resolve()
    if not guide_dir.is_dir():
        print(f"guide directory not found: {guide_dir}", file=sys.stderr)
        return 2
    paths = guide_files(guide_dir, args.files, args.all)
    if not paths:
        print("no guide files matched", file=sys.stderr)
        return 2
    port = args.port or free_port()
    process = None
    try:
        if args.no_start and not health(port):
            raise RuntimeError(f"no server is listening on port {port}")
        binary = find_binary(root, args.binary)
        process, port = start_server(root, port, binary)
        report = {
            "server": f"http://127.0.0.1:{port}",
            "started_server": process is not None,
            "files": [path.name for path in paths],
            "blocks": 0,
            "compiled": 0,
            "passed": 0,
            "failed": 0,
            "covered": 0,
            "uncovered": 0,
            "skipped": {},
            "uncovered_failures": [],
            "covered_failures": [],
            "audited_covered_failures": [],
        }
        for path in paths:
            text = path.read_text(encoding="utf-8")
            heading_list = headings(text)
            declared = file_declarations(text)
            for line, position, language, body in fenced_blocks(path):
                report["blocks"] += 1
                reason = skip_reason(language, body)
                if reason:
                    report["skipped"][reason] = report["skipped"].get(reason, 0) + 1
                    continue
                code = prepare_code(body)
                report["compiled"] += 1
                result = compile_code(port, code, args.timeout)
                if result.get("success"):
                    report["passed"] += 1
                    continue
                report["failed"] += 1
                diagnostics = diagnostic_text(result.get("diagnostics"))
                note = has_note_before(text, heading_list, position)
                known = known_reason(code, diagnostics, declared)
                item = {
                    "file": path.name,
                    "line": line,
                    "diagnostics": diagnostics,
                    "extension": known,
                    "has_compatibility_note": note,
                }
                if note or known:
                    report["covered"] += 1
                    report["covered_failures"].append(item)
                else:
                    report["uncovered"] += 1
                    report["uncovered_failures"].append(item)
        report["audited_covered_failures"] = [
            item for item in report["covered_failures"] if not item["extension"]
        ]
        report["audited_covered"] = len(report["audited_covered_failures"])
        if args.strict:
            failures = report["failed"]
        elif args.audit_covered:
            failures = report["uncovered"] + report["audited_covered"]
        else:
            failures = report["uncovered"]
        report["ok"] = failures == 0
        if args.json:
            print(json.dumps(report, indent=2, ensure_ascii=False))
        else:
            print("Guide snippet check")
            print(f"  server: {report['server']} ({'started' if report['started_server'] else 'reused'})")
            print(f"  files: {len(report['files'])}")
            print(
                f"  blocks: {report['blocks']} | compiled: {report['compiled']} | "
                f"passed: {report['passed']} | failed: {report['failed']} | "
                f"covered: {report['covered']} | audited: {report['audited_covered']} | "
                f"uncovered: {report['uncovered']}"
            )
            if report["skipped"]:
                skipped = ", ".join(f"{key}={value}" for key, value in sorted(report["skipped"].items()))
                print(f"  skipped: {skipped}")
            details = report["uncovered_failures"]
            if args.strict:
                details = report["uncovered_failures"] + (
                    report["covered_failures"] if args.show_covered else []
                )
            elif args.audit_covered:
                details = report["uncovered_failures"] + report["audited_covered_failures"]
            if details:
                print("  failures:")
                for item in details[: args.max_details]:
                    print(f"    {item['file']}:{item['line']} [{item['extension'] or 'unclassified'}]")
                    for diagnostic in item["diagnostics"]:
                        print(f"      {diagnostic}")
                if len(details) > args.max_details:
                    print(f"    ... {len(details) - args.max_details} more")
            elif report["covered"] and args.show_covered:
                print("  covered failures:")
                for item in report["covered_failures"][: args.max_details]:
                    print(f"    {item['file']}:{item['line']} [{item['extension'] or 'unclassified'}]")
            print("  result: OK" if report["ok"] else "  result: FAILED")
        return 0 if report["ok"] else 1
    except Exception as error:
        print(f"checker error: {error}", file=sys.stderr)
        return 2
    finally:
        if process is not None and process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()


if __name__ == "__main__":
    raise SystemExit(main())
