LABEL = "seguranca-revisada"


def label_state(events):
    relevant = [event for event in events
                if event.get("event") in ("labeled", "unlabeled")
                and (event.get("label") or {}).get("name") == LABEL]
    return max(relevant, key=lambda event: event["created_at"], default=None)


def approved(events, pushed_at):
    if pushed_at is None:
        return False
    last = label_state(events)
    if last is None or last["event"] != "labeled":
        return False
    return last["created_at"] > pushed_at
