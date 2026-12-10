import json
import os
import urllib.error
import urllib.parse
import urllib.request


API = "https://api.github.com"
MAINTAINERS = ("admin", "maintain")


class GitHub:
    def __init__(self, repository, token):
        self.repository = repository
        self.token = token

    @classmethod
    def from_env(cls):
        repository = os.environ.get("GITHUB_REPOSITORY")
        token = os.environ.get("GITHUB_TOKEN")
        if not repository or not token:
            return None
        return cls(repository, token)

    def get(self, path):
        request = urllib.request.Request(f"{API}/repos/{self.repository}/{path}", headers={
            "Accept": "application/vnd.github+json",
            "Authorization": f"Bearer {self.token}",
            "X-GitHub-Api-Version": "2022-11-28",
        })
        with urllib.request.urlopen(request, timeout=30) as response:
            return json.load(response)

    def label_events(self, number):
        events, page = [], 1
        while True:
            batch = self.get(f"issues/{number}/events?per_page=100&page={page}")
            events.extend(batch)
            if len(batch) < 100:
                return events
            page += 1

    def pushed_at(self, sha):
        runs = self.get(f"actions/runs?head_sha={sha}&per_page=100").get("workflow_runs", [])
        return min((run["created_at"] for run in runs), default=None)

    def maintainer(self, login):
        try:
            answer = self.get(f"collaborators/{urllib.parse.quote(login)}/permission")
        except urllib.error.HTTPError:
            return False
        return answer.get("role_name") in MAINTAINERS
