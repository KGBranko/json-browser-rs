"""Small in-memory M11 reference API and example-file server (Python stdlib)."""
import argparse
import copy
import json
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import ssl
import threading

LIMIT = 2 * 1024 * 1024
EXAMPLES = Path(__file__).resolve().parent


def valid_tasks(tasks):
    if not isinstance(tasks, list):
        return False
    keys = set()
    for task in tasks:
        if not isinstance(task, dict) or set(task) != {"id", "title", "notes", "done", "priority"}:
            return False
        for field in ("id", "title", "notes"):
            text = task[field]
            if not isinstance(text, str) or any(
                (ord(c) < 32 or 127 <= ord(c) <= 159 or c in "\u2028\u2029")
                and not (field == "notes" and c == "\n") for c in text
            ):
                return False
        if not task["id"] or task["id"] in keys or type(task["done"]) is not bool:
            return False
        if task["priority"] not in ("low", "normal", "high"):
            return False
        keys.add(task["id"])
    return True


class TaskServer(ThreadingHTTPServer):
    daemon_threads = True

    def __init__(self, address):
        super().__init__(address, Handler)
        self.tasks = json.loads((EXAMPLES / "task-manager.json").read_text(encoding="utf-8"))["state"]["tasks"]
        self.task_lock = threading.Lock()


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(EXAMPLES), **kwargs)

    def setup(self):
        super().setup()
        self.connection.settimeout(10)

    def reply(self, status, value):
        data = json.dumps(value, ensure_ascii=False, allow_nan=False).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        if self.path == "/api/tasks":
            with self.server.task_lock:
                tasks = copy.deepcopy(self.server.tasks)
            self.reply(200, {"tasks": tasks, "message": "Tasks loaded from server."})
        else:
            super().do_GET()

    def do_POST(self):
        self.close_connection = True
        if self.path != "/api/tasks":
            self.reply(404, {"error": "Unknown endpoint."})
            return
        if self.headers.get_content_type() != "application/json" or self.headers.get("Transfer-Encoding"):
            self.reply(400, {"error": "Expected uncompressed JSON with Content-Length."})
            return
        if self.headers.get("Content-Encoding", "identity") != "identity":
            self.reply(400, {"error": "Compressed bodies are unsupported."})
            return
        try:
            length = int(self.headers.get("Content-Length", "-1"))
            if not 0 <= length <= LIMIT:
                self.reply(413, {"error": "Body exceeds 2 MiB or has no valid length."})
                return
            data = self.rfile.read(length)
            if len(data) != length:
                raise ValueError("Incomplete body")
            body = json.loads(data)
            if not isinstance(body, dict) or set(body) != {"tasks"} or not valid_tasks(body["tasks"]):
                raise ValueError("Invalid task schema")
            # Ensure a subsequent GET also stays within the response bound.
            if len(json.dumps({"tasks": body["tasks"], "message": "Tasks loaded from server."}, ensure_ascii=False).encode("utf-8")) > LIMIT:
                self.reply(413, {"error": "Saved tasks exceed the response limit."})
                return
        except (ValueError, UnicodeError, RecursionError):
            self.reply(400, {"error": "Invalid JSON task data; saved tasks were preserved."})
            return
        with self.server.task_lock:
            self.server.tasks = body["tasks"]
        self.reply(200, {"message": "Tasks saved to server."})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bind", default="127.0.0.1")
    parser.add_argument("--port", type=int, default=8080)
    parser.add_argument("--cert", type=Path)
    parser.add_argument("--key", type=Path)
    args = parser.parse_args()
    if bool(args.cert) != bool(args.key):
        parser.error("--cert and --key must be supplied together")
    server = TaskServer((args.bind, args.port))
    if args.cert:
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(args.cert, args.key)
        server.socket = context.wrap_socket(server.socket, server_side=True)
    print(f"Serving task-manager.json and /api/tasks on {args.bind}:{server.server_port}; data lasts until this process exits.")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


if __name__ == "__main__":
    main()
