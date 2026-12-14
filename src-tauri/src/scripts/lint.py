"""Revisa un script de Python sin ejecutarlo y escribe el resultado en JSON."""

import json
import sys

path = sys.argv[1]
with open(path, encoding="utf-8-sig") as source_file:
    source = source_file.read()

diagnostics = []


def add(line, column, severity, rule, message):
    diagnostics.append(
        {"line": line or 1, "column": column or 1, "severity": severity, "rule": rule, "message": message}
    )


try:
    compile(source, path, "exec")
except SyntaxError as error:
    add(error.lineno, error.offset, "error", type(error).__name__, error.msg)
except ValueError as error:
    add(1, 1, "error", type(error).__name__, str(error))

# pyflakes es opcional; sin errores de sintaxis detecta nombres sin definir, imports sin usar, etc.
try:
    import pyflakes.api
except ImportError:
    analyzer_available = False
else:
    analyzer_available = True

if analyzer_available and not diagnostics:

    class Collector:
        def unexpectedError(self, filename, message):
            add(1, 1, "error", "UnexpectedError", str(message))

        def syntaxError(self, filename, message, lineno, offset, text):
            add(lineno, offset, "error", "SyntaxError", message)

        def flake(self, message):
            add(message.lineno, message.col + 1, "warning", type(message).__name__,
                message.message % message.message_args)

    pyflakes.api.check(source, path, Collector())

json.dump({"analyzerAvailable": analyzer_available, "diagnostics": diagnostics}, sys.stdout, ensure_ascii=False)
