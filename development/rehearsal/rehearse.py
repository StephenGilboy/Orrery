"""Tries the built server for the Claude app against the running app, on a real Pull request.

    python3 -I development/rehearsal/rehearse.py --server PATH --data-folder PATH \\
        [--pull-request 565|538] [--restart]

Orrery has to run already, with ORRERY_DATA_FOLDER set to the same data folder and that Pull request
of Polyphony open. #565, the usual one, is held against what is written below, and gets a Narration
for each Step, the first with three Annotations, and an explanation of one function's steps. Of #538,
a larger one, every part of every Step is read.
With --restart it then asks for Orrery to be stopped and started again, and goes on by itself. It
never stops a program that it didn't start. The server's log goes to standard error.
It refuses the data folder that Orrery uses otherwise, so nothing of this shows up in your walk.
Exit 0 if every line says ok, 1 if one says FAILED, 2 if it can't begin or can't go on.

It needs git and Python 3.9, which comes with Apple's command line tools, and nothing else.
"""
import argparse
import hashlib
import json
import os
import pwd
import queue
import re
import shutil
import sqlite3
import subprocess
import sys
import threading
import time
from itertools import zip_longest
from pathlib import Path

USUAL = "Library/Application Support/Orrery"
NOT_RUNNING = "The app is not running. Ask for Orrery to be opened, then try again."
NOTHING_OPEN = "No pull request is open. Ask for one to be opened in Orrery, then try again."
PATIENCE = 120  # seconds, for whoever stops and starts Orrery
SOON = 1.0  # second, until what was written is there
PART_LIMIT = 40_000  # bytes of content as JSON (D-99)
CLIENT = "local-agent-mode-orrery"  # what the Claude app calls itself (D-72)
WRITER = f"Claude ({CLIENT})"

# Each tool with the arguments that it can't do without.
TOOLS = {
    "pull_request": [],
    "steps": [],
    "step": ["step"],
    "function_source": ["side", "path", "name"],
    "function_steps": [],
    "set_narration": ["pull_request", "step", "text", "annotations"],
    "explain_function": ["pull_request", "path", "name", "steps", "inputs", "route"],
    "move_marker": ["pull_request", "step"],
}
READ_ONLY = {"pull_request", "steps", "step", "function_source", "function_steps"}

HEADS = {
    565: "bafd1098ce6e13b98fc68b04d5afef0aec1f852b",
    538: "58111b8b77bfd0e5b9cfc57ca75e982886740213",
}
# All below is of #565, from git and from reading it, not from a run.
TITLE = "feat(CTR-0011): Signed claims are for one call - its Tool, its..."
TOTALS = {
    "code": {"files": 1, "added": 10, "removed": 14},
    "tests": {"files": 5, "added": 76, "removed": 18},
    "paper_trail": {"files": 4, "added": 98, "removed": 3},
}
STEPS = [("What changed", "code:crates/counterpoint"), ("The proof", "tests"), ("The paper trail", "paper-trail")]
STEPS_TEXT = """\
Step 1: "What changed"
Package "counterpoint": crate in "crates/counterpoint"
File "crates/counterpoint/src/calls.rs": modified, +10 -14
Step 2: "The proof"
File "crates/counterpoint/tests/calls_behaviour.rs": modified, +56 -13
File "crates/counterpoint-wasm/tests/entry_points.rs": modified, +3 -2
File "edge/packages/counterpoint/test/acceptance.test.ts": modified, +2 -2
File "edge/packages/counterpoint/test/policy.test.ts": modified, +1 -1
File "edge/packages/counterpoint/test/security.test.ts": modified, +14 -0
Step 3: "The paper trail"
File "GLOSSARY.md": modified, +1 -1
File "development/backlog/followups/FU-0878-claims-carry-only-the-tools-scope.md": modified, +1 -1
File "development/backlog/pr-notes/CTR-0011.md": added, +95 -0
File "development/threat-model.md": modified, +1 -1
"""
CHANGES_OF_STEP_1 = [
    'Change 0: function "BoundMotifs::claims_for_call", only its comment changed, +7 -6',
    'Change 1: function "claims_for_routed", body changed, +3 -8',
]
FUNCTION = {"path": "crates/counterpoint/src/calls.rs", "name": "claims_for_routed"}
FUNCTION_LINES = {"base": (459, 492), "head": (460, 488)}
FUNCTION_AT_HEAD = """\
/// The Scope check and claims for a Tool [`BoundMotifs::route`] returned.
/// The claims carry the Tool's required Scope alone (D-409). Crate-private,
/// so no caller can pass a spec routing didn't return.
fn claims_for_routed(
    ctx: &CallContext,
    spec: &ToolSpec,
    now: UnixSeconds,
) -> Result<ScopeClaims, CounterpointError> {
    let required = spec.required_scope();
    if !ctx.token_scopes.allows(required) {
        return Err(missing_scope(spec));
    }
    let audience = spec.name().motif();
    let expires_at = now
        .get()
        .checked_add(CLAIM_LIFETIME_SECS)
        .ok_or(CounterpointError::TimeOutOfRange)
        .and_then(UnixSeconds::try_from)?;
    ScopeClaims::new(ClaimsFields {
        issuer: ctx.issuer.clone(),
        audience: audience.clone(),
        subject: ctx.subject.clone(),
        grant: ctx.grant.clone(),
        scopes: std::iter::once(required.clone()).collect(),
        issued_at: now,
        expires_at,
        request: ctx.request.clone(),
    })
}"""

# What Step 1 gets: line 469 decides what happens, and the diff alone leaves it out.
AT = {"side": "head", "path": FUNCTION["path"]}
ANNOTATIONS = [
    {**AT, "first": 460, "last": 462, "words": "Lines 460 to 462 say what this is for."},
    {**AT, "first": 469, "last": 469, "part": "!ctx.token_scopes.allows(required)", "words": "Line 469 asks."},
    {**AT, "first": 470, "last": 470, "part": None, "words": "Line 470 says no."},
]
# The same as `step` gives them back: the File by its place, the part by its first and last character.
GIVEN_BACK = [
    {"side": "head", "file": 0, "first": 460, "last": 462, "part": None, "words": ANNOTATIONS[0]["words"]},
    {"side": "head", "file": 0, "first": 469, "last": 469, "part": {"first": 8, "last": 41}, "words": "Line 469 asks."},
    {"side": "head", "file": 0, "first": 470, "last": 470, "part": None, "words": "Line 470 says no."},
]
NO_SUCH_LINES = "Annotation 2 names lines that no file of this step has on that side. Read the step again. " \
    "Nothing was changed."

# What stands inside the function, and what is said about it, by step and by input.
INSIDE = """\
Function "claims_for_routed" in "crates/counterpoint/src/calls.rs", as it is after the change
Input 1: "ctx", type "&CallContext"
Input 2: "spec", type "&ToolSpec"
Input 3: "now", type "UnixSeconds"
Gives "Result<ScopeClaims, CounterpointError>"
Step 1: decision "!ctx.token_scopes.allows(required)", line 469, uses input 1, input 2, calls something, \
and nobody knows where it is
Way 1 of step 1: "yes", to the end of the call
Way 2 of step 1: "no"
Step 2 in way 1 of step 1: action "missing_scope", line 470, uses input 2, calls "missing_scope" in this file
Step 3: action "checked_add · and_then", lines 473 to 477, kept as "expires_at", may leave to the end of the call, \
uses input 3, calls something, and nobody knows where it is
Step 4: action "std::iter::once", line 483, uses input 2, calls something, and nobody knows where it is
Step 5: action "ScopeClaims::new", lines 478 to 487, uses input 1, input 2, input 3, step 3, step 4, calls something \
imported
"""
NEW_CLAIMS = {"path": "crates/counterpoint/src/claims.rs", "name": "ScopeClaims::new"}
LINES = [
    {"number": 1, "name": "!ctx.token_scopes.allows(required)", "line": "Step 1 asks.", "ends": "Step 1 says no."},
    {"number": 2, "name": "missing_scope", "line": "Step 2 says why."},
    {"number": 3, "name": "checked_add · and_then", "line": "Step 3 counts.", "holds": "what step 3 counted"},
    {"number": 4, "name": "std::iter::once", "line": "Step 4 takes one."},
    {"number": 5, "name": "ScopeClaims::new", "line": "Step 5 puts it together.", "calls": NEW_CLAIMS},
]
INPUTS = [
    {"number": 1, "name": "ctx", "holds": "input 1"},
    {"number": 2, "name": "spec", "holds": "input 2"},
    {"number": 3, "name": "now", "holds": "input 3"},
]
OTHER_NAME = "Step 2 has another name. Take number and name from the same record of function_steps, and undo JSON's " \
    "escapes in the name. Nothing was changed."


class CannotGoOn(Exception):
    """Nothing after this could be believed."""


class Checks:
    """Prints one line for each, and remembers whether one failed."""

    def __init__(self):
        self.failed = 0

    def that(self, what, holds, instead=""):
        print(f"ok      {what}" if holds else f"FAILED  {what}: {instead}", flush=True)
        self.failed += not holds
        return holds

    def same(self, what, got, wanted):
        return self.that(what, got == wanted, f"wanted {short(wanted)}, got {short(got)}")


def short(value):
    text = repr(value)
    return text if len(text) <= 600 else f"{text[:600]}… ({len(text)} letters)"


class Server:
    """A server of ours, spoken to as the Claude app does: a line of JSON for each message."""

    def __init__(self, program, data):
        environment = {**os.environ, "ORRERY_DATA_FOLDER": str(data)}
        pipe = subprocess.PIPE
        self.process = subprocess.Popen([program], stdin=pipe, stdout=pipe, env=environment)
        self.lines, self.answers, self.last = queue.Queue(), {}, 0
        threading.Thread(target=self._read, daemon=True).start()
        client = {"name": CLIENT, "version": "0"}
        hello = {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": client}
        self.hello = self.wait(self.send("initialize", hello))
        self._write({"jsonrpc": "2.0", "method": "notifications/initialized"})

    def _read(self):
        for line in self.process.stdout:
            self.lines.put(line)
        self.lines.put(None)

    def _write(self, message):
        try:
            self.process.stdin.write(json.dumps(message).encode() + b"\n")
            self.process.stdin.flush()
        except OSError as error:
            raise CannotGoOn(f"the server doesn't read any more: {error}") from error

    def send(self, method, params):
        self.last += 1
        self._write({"jsonrpc": "2.0", "id": self.last, "method": method, "params": params})
        return self.last

    def wait(self, wanted):
        """The answer to the message with this id. Others that come first are kept."""
        while wanted not in self.answers:
            try:
                line = self.lines.get(timeout=90)
            except queue.Empty:
                raise CannotGoOn("the server gave no answer in 90 seconds") from None
            if line is None:
                raise CannotGoOn("the server has ended")
            answer = json.loads(line)
            if "result" not in answer:
                raise CannotGoOn(f"the server sent {short(answer)}")
            self.answers[answer["id"]] = answer["result"]
        return self.answers.pop(wanted)

    def ask(self, tool, **arguments):
        return self.send("tools/call", {"name": tool, "arguments": arguments})

    def told(self, asked):
        """The answer to a call as (answer, None), or as (None, the error in words)."""
        result = self.wait(asked)
        [block] = result["content"]
        if result.get("isError"):
            return None, block["text"]
        return json.loads(block["text"]), None

    def call(self, tool, **arguments):
        answer, error = self.told(self.ask(tool, **arguments))
        if error is not None:
            raise CannotGoOn(f"{tool} was refused: {error}")
        return answer

    def end(self):
        """Closing its input ends it, as when the Claude app quits. Gives its exit code."""
        self.process.stdin.close()
        try:
            return self.process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            self.process.kill()
            return "none in 10 seconds"


class Checkout:
    """What git itself says about the two Commits, without any setting of yours or of the checkout."""

    PLAIN = ["--no-ext-diff", "--no-textconv", "--no-color", "--no-renames", "--diff-algorithm=myers",
             "--indent-heuristic", "--src-prefix=a/", "--dst-prefix=b/"]

    def __init__(self, folder, base, head):
        self.folder, self.commits = folder, {"base": base, "head": head}

    def git(self, *arguments):
        environment = {**os.environ, "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1"}
        command = ["git", "--no-optional-locks", "--literal-pathspecs", "-C", self.folder, *arguments]
        done = subprocess.run(command, capture_output=True, env=environment)
        if done.returncode != 0:
            raise CannotGoOn(f"git failed: {done.stderr.decode(errors='replace').strip()}")
        return done.stdout.decode(errors="replace")

    def diff(self, form, *paths):
        return self.git("diff", *self.PLAIN, *form, *self.commits.values(), "--", *paths)

    def files(self):
        return sorted(self.diff(["--name-only", "-z"]).split("\0")[:-1])

    def text(self, side, path):
        """The lines of a File, or none if that Commit doesn't have it."""
        if not self.git("ls-tree", "--name-only", self.commits[side], "--", path):
            return []
        return self.git("cat-file", "blob", f"{self.commits[side]}:{path}").split("\n")

    def lines(self, path):
        """The changed lines of a File with three around them, in order, as `files_of_step` has them."""
        lines, old, new, in_hunk = [], 0, 0, False
        for line in self.diff(["-U3"], path).split("\n"):
            if start := re.match(r"@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@", line):
                old, new, in_hunk = int(start[1]), int(start[2]), True
            elif in_hunk and line[:1] in ("-", "+", " "):
                before, after = (old if line[0] != "+" else None), (new if line[0] != "-" else None)
                lines.append((line[0], before, after, line[1:]))
                old, new = old + (before is not None), new + (after is not None)
        return lines


LINE = re.compile(r"([-+ ]) (\d+|\.) (\d+|\.) (?:\d+|\.) \| (.*)", re.S)


def files_of_step(content):
    """Each File of a Step's content with its lines, as (mark, number before, number after, text)."""
    files, unknown = {}, []
    here = None
    for record in content.split("\n")[:-1]:
        if name := re.fullmatch(r'File (".*"): (?:added|deleted|modified)', record):
            here = files.setdefault(json.loads(name[1]), [])
        elif line := LINE.fullmatch(record):
            before, after = (None if number == "." else int(number) for number in line.group(2, 3))
            here.append((line[1], before, after, line[4]))
        elif not re.match(r"@@$|Change \d+: |Package \"|\\ no newline at the end$", record):
            unknown.append(record)
    return files, unknown


def read_all(server, checks, tool, **arguments):
    """The content of an answer to its last part, and how large the first is."""
    first = server.call(tool, **arguments)
    parts = [first]
    while len(parts) < first["parts"]:
        parts.append(server.call(tool, part=len(parts) + 1, **arguments))
    sizes = [len(json.dumps(part["repository_content"], ensure_ascii=False).encode()) - 2 for part in parts]
    faults = []
    for number, part in enumerate(parts, 1):
        inside = number > 1 and not parts[number - 2]["repository_content"].endswith("\n")
        goes_on = f"Call {tool} again with the same arguments and part {number + 1}." in part.get("next", "")
        wanted = (number, first["parts"], number < first["parts"], inside, first["pull_request"])
        got = (part["part"], part["parts"], goes_on, part.get("starts_inside_a_line", False), part["pull_request"])
        if got != wanted:
            faults.append(f"part {number} is {got}, not {wanted}")
    if max(sizes) > PART_LIMIT:
        faults.append(f"the largest has {max(sizes)} bytes")
    if len(parts) > 1:
        name = " ".join([tool, *map(str, arguments.values())])
        checks.that(f"{name} comes in {len(parts)} parts of {sizes} bytes", not faults, "; ".join(faults))
    elif faults:
        checks.that(f"{tool} is one part", False, "; ".join(faults))
    return first, "".join(part["repository_content"] for part in parts), sizes[0]


def compare_with_git(server, checks, checkout, numbers):
    """Reads each Step whole and holds each of its lines against git. Gives the content of each."""
    contents, seen, sizes = {}, [], {}
    for number in numbers:
        first, contents[number], size = read_all(server, checks, "step", step=number)
        sizes.setdefault(first["step"]["title"], size)
        files, faults = files_of_step(contents[number])
        faults = [f"unknown record {short(record)}" for record in faults]
        count = 0
        for path, lines in files.items():
            seen.append(path)
            count += len(lines)
            wanted = checkout.lines(path)
            if lines != wanted:
                pairs = zip_longest(lines, wanted)
                got, in_git = next(pair for pair in pairs if pair[0] != pair[1])
                faults.append(f"{path} has {len(lines)} lines, git {len(wanted)}; the first to differ is "
                              f"{short(got)}, in git {short(in_git)}")
        if not count:
            faults.append("it has no lines")
        what = f"step {number} has the {count} lines that git has, in {len(files)} files"
        checks.that(what, not faults, "; ".join(faults[:3]))
    checks.same("all steps together have each file that git has, once", sorted(seen), checkout.files())
    return contents, sizes


def steps_of(content):
    return [int(number) for number in re.findall(r"^Step (\d+): ", content, re.M)]


def check_tools(server, checks):
    checks.same("the server says who it is", server.hello["serverInfo"]["name"], "orrery")
    listed = server.wait(server.send("tools/list", {}))["tools"]
    needs = {tool["name"]: tool["inputSchema"].get("required", []) for tool in listed}
    checks.same("it lists its eight tools, with what each needs", list(needs.items()), list(TOOLS.items()))
    reading = {tool["name"] for tool in listed if tool["annotations"]["readOnlyHint"]}
    checks.same("five of them only read", reading, READ_ONLY)


def check_reading(server, checks, checkout):
    """What #565 is, by each tool that reads."""
    answer, content, _ = read_all(server, checks, "pull_request")
    checks.same("pull_request has the title and the number", content.split("\n")[:2],
                [f"Title: {json.dumps(TITLE)}", "Number: 565"])
    checks.same("pull_request has 10 files, by kind, with their lines", {kind: answer[kind] for kind in TOTALS}, TOTALS)
    message = "| The claims Cadence signs should be good for the one call they were made\n"
    checks.that("pull_request has the message", message in content, "its first sentence is missing")
    _, content, _ = read_all(server, checks, "steps")
    checks.same("steps has the three steps with their files", content, STEPS_TEXT)
    contents, _ = compare_with_git(server, checks, checkout, [1, 2, 3])
    changes = [record for record in contents[1].split("\n") if record.startswith("Change ")]
    checks.same("step 1 names the two functions that changed", changes, CHANGES_OF_STEP_1)
    for side, (first, last) in FUNCTION_LINES.items():
        source = server.call("function_source", side=side, **FUNCTION)
        numbered = source["repository_content"].rstrip("\n")
        checks.same(f"claims_for_routed is at lines {first} to {last} of the {side}",
                    (source["side"], source["first_line"], source["last_line"]), (side, first, last))
        in_git = checkout.text(side, FUNCTION["path"])[first - 1 : last]
        with_numbers = [f"{number} | {line}" for number, line in enumerate(in_git, first)]
        checks.same(f"its source in the {side} is git's, each line after its number", numbered.split("\n"), with_numbers)
        if side == "head":
            checks.same("and the one written down here", "\n".join(in_git), FUNCTION_AT_HEAD)


def check_two_at_once(server, checks, program, data):
    """The Claude app may call two tools at once, and runs two servers."""
    alone = [server.call("step", step=1), server.call("steps")]
    asked = [server.ask("step", step=1), server.ask("steps")]
    checks.same("two calls at once get the answers they get alone", [server.told(id)[0] for id in asked], alone)
    second = Server(program, data)
    asked = [(server, server.ask("step", step=2)), (second, second.ask("step", step=2))]
    one, other = (of.told(id)[0] for of, id in asked)
    checks.that("a second server answers beside the first, the same", one is not None and one == other, "they differ")
    checks.same("it ends when its input is closed", second.end(), 0)


class Kept:
    """What the state file has. It is opened for each look, and only to read."""

    def __init__(self, data, repository, commits):
        key = hashlib.sha256(os.path.realpath(repository).encode()).hexdigest()[:32]
        self.file = data / "repositories" / key / "state.sqlite"
        self.commits = tuple(commits.values())

    def one(self, query, *about):
        """The JSON in the one row that has this, or None."""
        try:
            connection = sqlite3.connect(f"{self.file.as_uri()}?mode=ro", uri=True, timeout=0.05)
            try:
                found = connection.execute(query, (*self.commits, *about)).fetchone()
            finally:
                connection.close()
        except sqlite3.OperationalError:
            return None  # The app is writing, or there is no file yet. The next look tells.
        return json.loads(found[0]) if found else None

    def event(self, subject):
        """The newest event about this, or None."""
        event = self.one("SELECT event FROM events WHERE base = ? AND head = ? AND subject = ?", subject)
        return event and event["kind"]

    def explanation(self, path, name):
        return self.one("SELECT explanation FROM explanations WHERE base = ? AND head = ? AND path = ? AND name = ?",
                        path, name)

    def narration(self, key):
        event = self.event(f"narration:{key}") or {}
        narration = event.get("NarrationSet", {}).get("narration")
        return narration and (narration["text"], narration["by"], narration["generated"], narration.get("annotations", []))

    def marker(self):
        return (self.event("marker") or {}).get("MarkerMoved")


def soon(checks, what, look, wanted):
    """Looks again and again until it is as wanted, for a second."""
    start = time.monotonic()
    while True:
        got = look()
        took = time.monotonic() - start
        if got == wanted or took > SOON:
            break
        time.sleep(0.01)
    holds = got == wanted and took <= SOON
    checks.that(f"{what} ({took * 1000:.0f} ms)", holds, f"wanted {short(wanted)}, got {short(got)}")


def narration_of(server, step):
    now = server.call("step", step=step)["step"]["narration"]
    return now and (now["text"], now["by"], now["generated"], now["annotations"])


def check_writing(server, checks, kept, id):
    """A Narration for each Step, the first with Annotations, and the Marker from Step 1 to Step 2.
    Gives the Narrations."""
    stamp = time.strftime("%H:%M:%S")
    server.call("move_marker", pull_request=id, step=1)
    told = []
    for step, (title, key) in enumerate(STEPS, 1):
        text = f"Rehearsal of {stamp}, step {step} of 3, “{title}”. If you read this in Orrery, the server " \
            "has reached the running app, and nobody pressed a key. It explains nothing."
        sent, back = (ANNOTATIONS, GIVEN_BACK) if step == 1 else ([], [])
        told.append((text, WRITER, True, back))
        answer = server.call("set_narration", pull_request=id, step=step, text=text, annotations=sent)
        now = answer["step"]["narration"]
        checks.same(f"set_narration answers with step {step} as it is then",
                    (answer["step"]["number"], now["text"], now["annotation_count"]), (step, text, len(sent)))
        stored = (text, WRITER, True, [{"part": None, **one} for one in sent])
        soon(checks, f"the state file has the narration of step {step}", lambda: kept.narration(key), stored)
        soon(checks, f"the server reads it back from step {step}", lambda: narration_of(server, step), told[-1])
    wrong = [ANNOTATIONS[0], {**AT, "first": 99_999, "last": 99_999, "words": "There is no such line."}]
    asked = server.ask("set_narration", pull_request=id, step=1, text="Nobody gets this.", annotations=wrong)
    checks.same("an annotation at a line that isn't there is refused by its number", server.told(asked)[1], NO_SUCH_LINES)
    checks.same("and step 1 keeps what it had", narration_of(server, 1), told[0])
    checks.same("before the move the marker is on step 1", server.call("steps")["marker"], 1)
    answer = server.call("move_marker", pull_request=id, step=2)
    checks.same("move_marker answers with step 2", (answer["step"]["number"], answer["step"]["marker"]), (2, True))
    soon(checks, "the state file has the marker on step 2", kept.marker, STEPS[1][1])
    soon(checks, "the server says that the marker is on step 2", lambda: server.call("steps")["marker"], 2)
    checks.same("and that all three steps have a narration", server.call("steps")["with_narration"], [1, 2, 3])
    print(f"wrote   at {time.strftime('%H:%M:%S')}, all of it", flush=True)
    return told


def explanation_of(server):
    return server.call("function_steps", **FUNCTION)["explanation"]


def check_explaining(server, checks, kept, id):
    """The steps of the function that changed, and a line for each. Gives what function_steps says of them then."""
    # Of an earlier run there can be an explanation, and then the content names a function more.
    answer = server.call("function_steps", **FUNCTION)
    inside = answer["repository_content"].split("Named 1: ")[0]
    checks.same("function_steps has the steps of claims_for_routed, as they are in the head",
                (answer["side"], inside), ("head", INSIDE))
    explain = {"pull_request": id, **FUNCTION, "steps": LINES, "inputs": INPUTS, "route": []}
    answer = server.call("explain_function", **explain)
    checks.same("explain_function took five steps and three inputs", answer,
                {"pull_request": id, "explained": {"steps": 5, "inputs": 3, "route": 0}})
    whole = [{"ends": None, "holds": None, "calls": None, **line} for line in LINES]
    stored = {"function": FUNCTION, "side": "head", "steps": whole, "inputs": INPUTS, "route": [], "by": WRITER,
              "generated": True}
    soon(checks, "the state file has the explanation", lambda: kept.explanation(**FUNCTION), stored)

    def without_name(one):
        return {key: value for key, value in one.items() if key != "name"}

    # The function that step 5 calls is the first in the content that is named.
    lines = [{**without_name(line), "calls": line["calls"] and 1} for line in whole]
    told = {"steps": lines, "inputs": [without_name(one) for one in INPUTS], "route": [], "by": WRITER,
            "generated": True}
    soon(checks, "function_steps gives it back", lambda: explanation_of(server), told)
    named = f"Named 1: {json.dumps(NEW_CLAIMS['name'])} in {json.dumps(NEW_CLAIMS['path'])}\n"
    content = server.call("function_steps", **FUNCTION)["repository_content"]
    checks.same("and names the function that step 5 calls", content, INSIDE + named)
    wrong = [{**one, "number": one["number"] + 1, "line": "Nobody gets this."} for one in LINES]
    asked = server.ask("explain_function", **{**explain, "steps": wrong})
    checks.same("one in which every number is one too high is refused by its first step", server.told(asked)[1],
                OTHER_NAME)
    checks.same("and the function keeps what it had", explanation_of(server), told)
    return told


def wait_for(server, what, done):
    """Asks the server, with a tool that only reads, until it says what is waited for."""
    end = time.monotonic() + PATIENCE
    while time.monotonic() < end:
        answer, error = server.told(server.ask("pull_request"))
        if done(answer, error):
            return
        time.sleep(0.2)
    raise CannotGoOn(f"{what} in {PATIENCE} seconds; the last answer was {short(error or 'a pull request')}")


def check_restart(server, checks, id, told, explained):
    """The app is stopped and started again by somebody else, while this server goes on."""
    before = server.call("pull_request")
    print("NOW STOP ORRERY", flush=True)
    wait_for(server, "Orrery wasn't stopped", lambda answer, error: error == NOT_RUNNING)
    calls = {
        "pull_request": {}, "steps": {}, "step": {"step": 1},
        "function_source": {"side": "head", **FUNCTION}, "function_steps": FUNCTION,
        "set_narration": {"pull_request": id, "step": 1, "text": "Nobody gets this.", "annotations": []},
        "explain_function": {"pull_request": id, **FUNCTION, "steps": [], "inputs": [], "route": []},
        "move_marker": {"pull_request": id, "step": 3},
    }
    words = {tool: server.told(server.ask(tool, **arguments))[1] for tool, arguments in calls.items()}
    checks.same("with Orrery stopped every tool says so", words, dict.fromkeys(TOOLS, NOT_RUNNING))
    print("NOW START ORRERY AGAIN", flush=True)
    odd = []

    def is_open(answer, error):
        if error not in (None, NOT_RUNNING, NOTHING_OPEN):
            odd.append(error)
        return error is None

    wait_for(server, "Orrery didn't open its pull request again", is_open)
    checks.same("while it started, the server said only that it isn't running or has nothing open", odd, [])
    checks.same("the same server answers again, with the same pull request", server.call("pull_request"), before)
    for step, wanted in enumerate(told, 1):
        checks.same(f"the narration of step {step} is still there", narration_of(server, step), wanted)
    checks.same("the marker is still on step 2", server.call("steps")["marker"], 2)
    checks.same("the explanation of claims_for_routed is still there", explanation_of(server), explained)


def check_parts(server, checks, checkout):
    """A Pull request with Steps too large for one answer (FU-0070)."""
    _, content, _ = read_all(server, checks, "steps")
    _, sizes = compare_with_git(server, checks, checkout, steps_of(content))
    # A line hardly ever ends at the limit. The page for the Claude app asks for this part (FU-0075).
    size = sizes.get("The proof", 0)
    checks.that(f"part 1 of The proof is a full one, {size} bytes", size > 0.95 * PART_LIMIT, "it is too small")


def is_the_usual(data):
    """Whether this is Orrery's own data folder or stands in it, whatever HOME says."""
    homes = {pwd.getpwuid(os.getuid()).pw_dir, os.environ.get("HOME", "")}
    usual = [(Path(home) / USUAL).resolve() for home in homes if home]
    # On a Mac two spellings can be one folder, so folders are compared and not only paths.
    return any(
        place == folder or (place.exists() and folder.exists() and place.samefile(folder))
        for place in [data, *data.parents]
        for folder in usual
    )


def look_first(arguments):
    """The data folder, the checkout and the program, or all that is missing, in one list."""
    data, program = Path(arguments.data_folder).resolve(), Path(arguments.server).resolve()
    missing, recent = [], {}
    if not (program.is_file() and os.access(program, os.X_OK)):
        missing.append(f"no program at {program}")
    if is_the_usual(data):
        missing.append(f"{data} is the data folder that Orrery uses otherwise: give one of the run's own")
    else:
        try:
            recent = json.loads((data / "recent.json").read_text())
            head = (recent["pull_request"] or {}).get("head")
            if head != HEADS[arguments.pull_request]:
                missing.append(f"#{arguments.pull_request} of Polyphony is not what is open in {data}")
            if not Path(recent["repository"]).is_dir():
                missing.append(f"no checkout at {recent['repository']}")
        except (OSError, ValueError, KeyError, TypeError) as error:
            missing.append(f"no recent.json to read in {data}, so Orrery doesn't run there: {error}")
    if not shutil.which("git"):
        missing.append("git is not installed")
    if missing:
        raise CannotGoOn("\n        ".join(missing))
    return str(program), data, recent["repository"]


def rehearse(arguments, checks):
    program, data, repository = look_first(arguments)
    built = time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(os.path.getmtime(program)))
    print(f"trying  {program}, built {built}", flush=True)
    server = Server(program, data)
    check_tools(server, checks)
    wait_for(server, "No pull request was open", lambda answer, error: error != NOTHING_OPEN)
    id = server.call("pull_request")["pull_request"]
    checks.same("the open pull request is the one asked for", id["head"], HEADS[arguments.pull_request])
    if checks.failed:
        raise CannotGoOn("nothing else would fit")
    checkout = Checkout(repository, id["base"], id["head"])
    checks.same("its base is the commit before it", id["base"], checkout.git("rev-parse", f"{id['head']}^1").strip())
    check_two_at_once(server, checks, program, data)
    if arguments.pull_request == 538:
        check_parts(server, checks, checkout)
    else:
        check_reading(server, checks, checkout)
        kept = Kept(data, repository, id)
        told = check_writing(server, checks, kept, id)
        explained = check_explaining(server, checks, kept, id)
        if arguments.restart:
            check_restart(server, checks, id, told, explained)
    checks.same("the server ends when its input is closed", server.end(), 0)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--server", required=True)
    parser.add_argument("--data-folder", required=True)
    parser.add_argument("--pull-request", type=int, choices=HEADS, default=565)
    parser.add_argument("--restart", action="store_true")
    arguments = parser.parse_args()
    if arguments.restart and arguments.pull_request != 565:
        parser.error("--restart is for #565")
    checks = Checks()
    try:
        rehearse(arguments, checks)
    except CannotGoOn as why:
        print(f"STOPPED {why}", flush=True)
        return 2
    print(f"{checks.failed} FAILED" if checks.failed else "All ok", flush=True)
    return 1 if checks.failed else 0


if __name__ == "__main__":
    sys.exit(main())
