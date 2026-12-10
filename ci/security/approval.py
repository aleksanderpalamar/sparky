LABEL = "security-reviewed"


def label_state(events):
    relevant = [event for event in events
                if event.get("event") in ("labeled", "unlabeled")
                and (event.get("label") or {}).get("name") == LABEL]
    return max(relevant, key=lambda event: event["created_at"], default=None)


def human(actor):
    return actor.get("type") == "User" and bool(actor.get("login"))


def approved(events, pushed_at, maintainer):
    if pushed_at is None:
        return False
    last = label_state(events)
    if last is None or last["event"] != "labeled" or last["created_at"] <= pushed_at:
        return False
    actor = last.get("actor") or {}
    return human(actor) and maintainer(actor["login"])
