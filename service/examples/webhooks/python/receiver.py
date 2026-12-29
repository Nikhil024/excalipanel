"""Takes webhooks of Excalipanel, checks who they're from, and does each once.

    pip install -r requirements.txt
    WEBHOOK_SECRET=whsec_... python3 receiver.py [port]
"""
import json
import os
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from standardwebhooks import Webhook, WebhookVerificationError

LONGEST = 1024 * 1024
webhook = Webhook(os.environ["WEBHOOK_SECRET"])
# Keep these in your database, together with what you do for them. An event can come again for up to 30 days
done = set()


def handle(event):
    data = event["data"]
    print(event["type"], data["id"], (data.get("record") or {}).get("name", ""), flush=True)


class Receiver(BaseHTTPRequestHandler):
    def do_POST(self):
        length = int(self.headers.get("content-length") or 0)
        if length > LONGEST:
            return self.answer(413)
        # the body as it came, as it's this that's signed. JSON that's read and written again can be another one
        body = self.rfile.read(length)
        try:
            webhook.verify(body, dict(self.headers.items()))
        except WebhookVerificationError as e:
            print("refused:", e, flush=True)
            return self.answer(400)
        event_id = self.headers["webhook-id"]
        if event_id in done:
            print("again", event_id, flush=True)
            return self.answer(204)
        # if this fails the answer is no 2xx, and it comes again
        handle(json.loads(body))
        done.add(event_id)
        self.answer(204)

    def answer(self, status):
        self.send_response(status)
        self.send_header("content-length", "0")
        self.end_headers()

    def log_message(self, *args):
        pass


if __name__ == "__main__":
    server = ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1]) if len(sys.argv) > 1 else 9000), Receiver)
    print("listening on", server.server_port, flush=True)
    server.serve_forever()
