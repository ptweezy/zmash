#!/usr/bin/env python3
"""Starts jobs again that never got a machine.

repeat.py [--do] RUN    says why a run of a workflow failed. With --do, it starts the failed jobs again if they can't help it.

GitHub doesn't always have enough Macs. A job that waits for one is canceled after about 15 minutes, and says "The job was
not acquired by Runner of type hosted even after multiple attempts". Nothing of ours has run then. A job that did run is
never repeated, whatever happened: a test that fails now and then is a mistake that somebody has to find. Only a job called
"Summary" or "Table" is, because it can fail if there is something missing that it wants to sum up.
"""
import re, subprocess, sys
from urllib.parse import quote

from github import REPOSITORY, api, api_list, clean, report

REASON = "was not acquired by Runner of type hosted"
MOST = 3  # times
SUMMARY = re.compile("(.* / )?(Summary|Table)")


def got_no_machine(job):
    """Whether this is why a job hasn't passed. GitHub only says so in a note (an annotation), and the job has no log."""
    if job["runner_id"] or job["steps"]:
        return False
    return any(REASON in note["message"] for note in api(f"check-runs/{job['id']}/annotations"))


def decide(run):
    """(whether to start it again, why)"""
    if run["status"] != "completed" or run["conclusion"] != "failure":
        return False, f"it is {run['conclusion'] or run['status']}, so there is nothing to repeat"
    bad = [j for j in api_list(f"actions/runs/{run['id']}/jobs?filter=latest", "jobs") if j["conclusion"] not in ("success", "skipped", "neutral")]
    unlucky = [j for j in bad if got_no_machine(j)]
    names = ", ".join(clean(j["name"]) for j in unlucky)
    if not unlucky:
        return False, "all jobs had a machine, so somebody has to look at it"
    if failed := [j for j in bad if j not in unlucky and not SUMMARY.fullmatch(j["name"])]:
        others = ", ".join(clean(j["name"]) for j in failed)
        return False, f"there was no machine for {names}, but these failed for another reason, and somebody has to look at them: {others}"
    if run["run_attempt"] > MOST:
        return False, f"there was no machine for {names}, and this was try {run['run_attempt']}. That is enough: start it by hand when GitHub has more"
    if run["event"] in ("push", "pull_request"):  # A repeated old run would cancel the one for the newest commit.
        newest = api(f"actions/workflows/{run['workflow_id']}/runs?event={run['event']}&branch={quote(run['head_branch'], safe='')}&per_page=1")["workflow_runs"]
        if newest and newest[0]["id"] != run["id"]:
            return False, f"there was no machine for {names}, but there is a newer run for the same branch"
    return True, f"there was no machine for {names}, and everything else is fine"


def main():
    args = sys.argv[1:]
    do = args[:1] == ["--do"]
    if len(args) != 1 + do or not args[-1].isdecimal():
        sys.exit(__doc__)
    run = api(f"actions/runs/{args[-1]}")
    again, why = decide(run)
    if again and do:
        subprocess.run(["gh", "run", "rerun", str(run["id"]), "--failed", "-R", REPOSITORY], check=True)
    result = "Its failed jobs " + ("start again" if do else "would start again") if again else "It isn't repeated"
    report(f"[{clean(run['name'])} {run['run_number']}, try {run['run_attempt']}]({run['html_url']}): {why}. {result}.")


if __name__ == "__main__":
    main()
