#!/usr/bin/env python3
"""commits.py - fails if a commit names an AI agent as one of its authors.

  commits.py [RANGE]   looks at all commits up to HEAD, or at those of a range such as main..HEAD. If the description of a pull request
                       is in the variable DESCRIPTION, it looks at that, too, because it can become the message of a commit
  commits.py --test    tries the rules below on examples

Contributions that were made with the help of an agent are welcome, but this project doesn't advertise specific agents. So it doesn't
accept a "Co-Authored-By" line that names one, nor a line such as "Generated with" and a name. The author of a commit counts, too,
because GitHub makes a "Co-Authored-By" line of every author when it squashes a pull request.
"""
import os, re, subprocess, sys

LINE = re.compile(r"^\W*((?:co[- ]?authored|assisted|created|generated|made|written)[- ]?(?:by|with)\b[\s:]*(.+))$", re.I | re.M)
# These names are enough by themselves. The list can't be complete: please add what is missing.
AGENTS = re.compile(
    r"\b(aider|amazon q|anthropic|augment ?(code|agent)|chatgpt|codeium|codex|copilot|cursor ?agent|deepseek|gemini[ -](cli|code)|google-labs-jules"
    r"|gpt-?\d|grok|openai|opencode|openhands|qwen|replit|roo ?code|swe-agent|windsurf)",
    re.I,
)
# These are also names of people, or words. So they only count with "[bot]", with a number behind them, or with the address of an agent.
SHARED = r"\b(amp|claude|cline|cody|cursor|devin|droid|gemini|jules|junie|kiro|sweep|warp)\b"
SHARED_BOT = re.compile(rf"{SHARED}.*(\[bot\]|\bagent\b|\bai\b|\bcode\b|\d)", re.I)
ADDRESS = re.compile(
    r"^(\d+\+)?(claude|cursor|devin|gemini)@users\.noreply\.github\.com$"
    r"|^(no-?reply|agents?|ai|bot|amp|claude|cody|cursor|devin|droid|gemini|jules|junie|kiro)@([\w-]+\.)*"
    r"(ampcode|anthropic|cline|cognition|cursor|devin|factory|google|jetbrains|kiro|openai|sourcegraph|warp|x)\.\w+$",
    re.I,
)


def names_agent(who):
    """Whether NAME <ADDRESS> is an agent, or mentions one"""
    name, _, address = who.partition("<")
    address = address.strip(" >\t\r")
    words = f"{name} {re.sub(r'^[0-9]+[+]', '', address.partition('@')[0])}"  # GitHub puts a number in front, and a domain isn't an agent
    return bool(AGENTS.search(words) or SHARED_BOT.search(name) or "[bot]" in address and re.search(SHARED, address, re.I) or ADDRESS.match(address))


def test():
    refused = (
        "Claude <noreply@anthropic.com>", "Claude 9 <someone@example.org>", "claude[bot] <1+claude[bot]@users.noreply.github.com>", "Claude <81847+claude@users.noreply.github.com>",
        "Copilot <175728472+Copilot@users.noreply.github.com>", "copilot-swe-agent[bot] <1+copilot-swe-agent[bot]@users.noreply.github.com>", "Codex <codex@openai.com>",
        "Cursor <cursoragent@cursor.com>", "Devin AI <1+devin-ai-integration[bot]@users.noreply.github.com>", "Jane Doe (with Copilot) <jane@example.org>", "aider (some model) <aider@aider.chat>",
        "[Claude Code](https://example.org)", "gemini-cli <1+gemini-cli@users.noreply.github.com>", "google-labs-jules[bot] <1+google-labs-jules[bot]@users.noreply.github.com>", "Amp <amp@ampcode.com>", "ChatGPT", "Junie <junie@jetbrains.com>",
    )  # fmt: skip
    accepted = (
        "Jane Doe <jane@example.org>", "Claude Dupont <claude.dupont@example.fr>", "Claude <claude@example.fr>", "Devin Smith <devin@example.org>", "Jules Verne <12345678+jverne@users.noreply.github.com>",
        "Cody Jones <cody99@example.org>", "Patsy Cline <patsy@example.org>", "Kiro Gligorov <kiro@example.mk>", "Jane Doe <jane@openai.com>", "Jane Doe <jane.doe@anthropic.com>",
        "GitHub <noreply@github.com>", "dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>", "github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
    )  # fmt: skip
    wrong = [f"accepted, but names an agent: {w}" for w in refused if not names_agent(w)] + [f"refused, but doesn't: {w}" for w in accepted if names_agent(w)]
    message = "Subject\n\nText, co-authored by hand.\n\n* Generated with [C](d)\nco-authored-by: A <a@example.org>\nCo-Authored-By: B <b@example.org>\r\n"
    if [who.strip() for _, who in LINE.findall(message)] != ["[C](d)", "A <a@example.org>", "B <b@example.org>"]:
        wrong.append(f"found the wrong lines: {LINE.findall(message)}")
    print("\n".join(wrong) or f"All {len(refused) + len(accepted)} examples are right")
    return bool(wrong)


def main():
    if sys.argv[1:] == ["--test"]:
        return test()
    form = "%H%x00%an <%ae>%x00%cn <%ce>%x00%s%x00%B%x01"
    log = subprocess.run(["git", "log", f"--format={form}", *(sys.argv[1:] or ["HEAD"]), "--"], check=True, capture_output=True, text=True, errors="replace").stdout
    commits, found = [c.strip("\n").split("\0") for c in log.split("\1") if c.strip("\n")], []
    lines = lambda text: [line.strip() for line, who in LINE.findall(text) if names_agent(who)]
    for commit, author, committer, subject, message in commits:
        them = [f"the {what} {who}" for what, who in (("author", author), ("committer", committer)) if names_agent(who)]
        found += [f'{commit[:10]} "{subject}" has {what}' for what in them + [f'the line "{line}"' for line in lines(message)]]
    found += [f'The description of the pull request has the line "{line}"' for line in lines(os.environ.get("DESCRIPTION") or "")]
    print(f"{len(commits)} commits. Lines and authors that name an agent: {len(found) or 'none'}")
    if not found:
        return 0
    print("\n".join(found))
    help_ = (
        "AI-assisted contributions are welcome, but this project doesn't accept commits that name the agent. Please remove what is listed here: "
        '"git commit --amend" changes the last commit, and "git rebase -i main" with "reword" earlier ones. Then push with --force-with-lease.'
    )
    print(f"::error title=A commit names an AI agent::{help_}" if os.environ.get("GITHUB_ACTIONS") else help_)
    return 1


if __name__ == "__main__":
    sys.exit(main())
