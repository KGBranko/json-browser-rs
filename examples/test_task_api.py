"""Run with: python -m unittest discover -s examples -p test_task_api.py"""
import http.client
import json
import threading
import unittest
from serve_task_api import TaskServer


class ReferenceApiTest(unittest.TestCase):
    def test_save_load_and_invalid_body_preservation(self):
        server = TaskServer(("127.0.0.1", 0))
        worker = threading.Thread(target=server.serve_forever, daemon=True)
        worker.start()

        def request(method, path, value=None):
            connection = http.client.HTTPConnection(*server.server_address, timeout=3)
            body = None if value is None else json.dumps(value)
            connection.request(method, path, body, {"Content-Type": "application/json"})
            response = connection.getresponse()
            data = response.read()
            status = response.status
            connection.close()
            return status, data

        try:
            status, data = request("GET", "/task-manager.json")
            self.assertEqual(status, 200)
            self.assertEqual(json.loads(data)["version"], 1)
            tasks = [{"id": "a", "title": "Saved from test", "notes": "First line\nSecond line é", "done": False, "priority": "high"}]
            self.assertEqual(request("POST", "/api/tasks", {"tasks": tasks})[0], 200)
            status, data = request("GET", "/api/tasks")
            self.assertEqual((status, json.loads(data)["tasks"]), (200, tasks))
            self.assertEqual(request("POST", "/api/tasks", {"tasks": [{"id": "broken"}]})[0], 400)
            self.assertEqual(json.loads(request("GET", "/api/tasks")[1])["tasks"], tasks)
            self.assertEqual(request("POST", "/api/tasks", {"tasks": tasks * 2})[0], 400)
            for field, value in [("title", "Bad\nTitle"), ("id", "Bad\nKey"), ("notes", "Bad\rNote"), ("notes", "Bad\tNote")]:
                invalid = [{**tasks[0], field: value}]
                self.assertEqual(request("POST", "/api/tasks", {"tasks": invalid})[0], 400)
                self.assertEqual(json.loads(request("GET", "/api/tasks")[1])["tasks"], tasks)
            invalid = [{**tasks[0], "priority": "unknown"}]
            self.assertEqual(request("POST", "/api/tasks", {"tasks": invalid})[0], 400)
            self.assertEqual(json.loads(request("GET", "/api/tasks")[1])["tasks"], tasks)
        finally:
            server.shutdown()
            server.server_close()
            worker.join(timeout=3)


if __name__ == "__main__":
    unittest.main()
