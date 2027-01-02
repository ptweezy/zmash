# How to make a release

You choose a version, write down what is new, and push a tag. GitHub's machines then build the packages for all platforms, test them,
and make a draft of the release. You look at the draft and publish it. The crate then goes to crates.io by itself, so every version
is in both places, with the same bytes. Nobody else sees the draft before you publish it, but the runs on GitHub, their logs and the
packages in them are always public, as they are for every push.

Everything that a release does also happens in a rehearsal, and every night when something is new, except for what `ci/nights.py`
leaves out. So if the last nightly run was green, a release is mostly waiting.

## Once, before the first release

crates.io has to know which workflow may upload the crate. The first line of the table sets that up. Without it, a version only gets
to GitHub. The other settings make a release safer, but nothing here needs them to work. Only an owner of the crate or the repository
can change them.

| Where | What | Why |
|---|---|---|
| [crates.io, settings of the crate](https://crates.io/crates/zmash/settings), Trusted Publishing, Add, GitHub | Owner `ptweezy`, repository `zmash`, workflow `crate.yml`, environment `release` | Then crates.io gives this workflow a key for the upload, for 30 minutes. There is no other key that somebody could steal. |
| the same page, once that has worked | Only allow trusted publishing | Nobody can upload a version from anywhere else, also not with a token of the owner. So there is none without a release here. |
| Settings, Environments, `release` | Deployment branches and tags: only the tags `v*` | Then no branch can use that key. GitHub makes this environment when `crate.yml` runs for the first time, or you do it before. |
| Settings, General, Releases | Enable release immutability | Nobody can change the files of a published release or move its tag, also not somebody who has stolen a password. The text can still be changed. It only counts for releases that are made afterward. |
| Settings, Rules, Rulesets, a new one for tags | `v*`: restrict updates and deletions | The same for the time before it is published. You then have to switch it off to delete the tag of a release that went wrong. |
| Settings, Actions, General | Require actions to be pinned to a full-length commit SHA | They are, and this way it stays so. |
| Settings, Actions, General | Require approval for all external contributors | Nobody can use our machines with a pull request before you have had a look at it. |
| your own account, Settings, Notifications, Actions | mails for failed workflows | This is how you hear of a night that failed. |

## Making a release

1. **Is everything fine?** Look at the last run of [Nightly](https://github.com/ptweezy/zmash/actions/workflows/nightly.yml). It has
   to be green for the commit that you want to release. If it is older, if `ci/nights.py` leaves something out, or if you want to be
   sure, start a rehearsal, which takes as long as a release:

       gh workflow run release.yml --ref main

2. **Choose the version.** As long as it starts with `0`, a change that programs have to be adapted to turns `0.1.3` into `0.2.0`,
   and any other change turns it into `0.1.4`. If people should try a version before the real one, call it `0.2.0-rc.1`: it is marked
   as a pre-release, and GitHub doesn't offer it as the latest version. The very first release can keep the version that is already
   there. Step 3 is the same for it.

3. **Write it everywhere**, with a script. It changes the manifests, the lock files and the C header, and moves what is under
   "Unreleased" in `CHANGELOG.md` to a section for this version.

       git switch main && git pull
       ci/release/version.py --set 0.2.0

   Read that section as if you used the library and didn't know its code. It becomes the first part of the release's text. Is
   anything missing? After pre-releases, include what their sections say, too, because most people haven't tried them. Then commit
   it, push it, and wait until the workflow Test has passed.

       git commit -a -m "Version 0.2.0" && git push

4. **Push the tag**, and nothing else with it. GitHub doesn't start anything if more than three tags arrive at once, or if the
   message of the commit has `[skip ci]` in it. If you have a key for signing, use `git tag -s`.

       git tag -a v0.2.0 -m "Version 0.2.0" && git push origin v0.2.0

5. **Wait** for the run of [Release](https://github.com/ptweezy/zmash/actions/workflows/release.yml). It checks the version, builds all
   packages, writes down their checksums, runs all tests, writes the text, and makes the draft. If GitHub has no machine for a job,
   `repeat.yml` starts it again by itself. If something fails, see below.

6. **Look at the draft** once the run is green. The run's summary links to it, and so does the list of
   [releases](https://github.com/ptweezy/zmash/releases).
   - Is it the right version, with the right text?
   - Does the table say what you expect? Most of the common platforms should be tested, on a real CPU or in an emulator. Is there
     a section "Not tested this time", and is that all right?
   - Is a platform or a test missing that the last release had? The summary of the job "Notes" says it at the top. Nothing
     fails for this reason, because Rust gives up a platform now and then.
   - Do the tables in `SPEED.md` look like those of the last version?
   - Does it have as many files as the summary of the run says?
   - Download the package for your own computer, and try it. This builds two test programs with it, and runs them:

         ci/test-package.sh zmash-0.2.0-x86_64-unknown-linux-gnu.tar.gz

7. **Publish it**, with the button "Publish release" at the end of the page for editing the draft. If there is already a higher
   version, such as `0.2.0` when you fix `0.1.3`, first clear the checkbox "Set as the latest release". From then on, everybody can
   see it, and its files stay as they are.

8. **Look at the run of [Crate](https://github.com/ptweezy/zmash/actions/workflows/crate.yml).** It starts by itself, and takes about
   two minutes. It makes the crate again from the commit of the tag, compares it with the one in the release, and uploads it to
   [crates.io](https://crates.io/crates/zmash). What is there stays there: nobody can replace it, and `cargo yank` only keeps new
   projects from using it.

9. **Check it like a user**: download one file and `SHA256SUMS`, and try the commands in the folded part "Checking a download". In a new project, try
   `cargo add zmash`.

The packages for C and JavaScript don't go to any registry.

## If something is wrong

**The job "Version and commit" fails.** Its log says which file has which version, or that the commit isn't on the main branch. Fix
that, delete the tag, and go back to step 3. As long as nothing is published, a tag can be deleted and made again:

    git push origin :refs/tags/v0.2.0 && git tag -d v0.2.0

**Another job fails.** Its last lines say why.

- *"The job was not acquired by Runner of type hosted"*: there was no machine. After three more tries, `repeat.yml` gives up. Then wait an
  hour, and press "Re-run failed jobs".
- *A download that failed, or a machine that disappeared*: "Re-run failed jobs". Jobs that have passed don't run again, and the
  packages stay the same. They are kept for 7 days. After that, only "Re-run all jobs" helps.
- *A test that failed*: assume that it has found a mistake until you know better. The log says how to repeat it on your computer. Fix
  it on the main branch, with a test, delete the tag, and go back to step 3 with the same version. If it can't be repeated, find out
  why before you release anything: a mistake that only shows up sometimes is still a mistake.
- *The last job*: "Re-run failed jobs". It continues where it stopped, and in the end it compares the checksum of every file.
- *The upload to crates.io*, after the release is published: its log says what is missing. If crates.io doesn't know the workflow yet, add it
  there (see above). Then press "Re-run failed jobs", or start it by hand. It does nothing if the crate is there already.

      gh workflow run crate.yml --ref v0.2.0

**The run fails, but none of its jobs did.** Then one workflow doesn't match another that it calls, for example because an input has
the wrong type. Only the page of the run says so, under "Annotations". Neither `gh` nor a log shows it.

**Something in the draft isn't right.** You can change the text, but don't replace files. Delete the draft and the tag, fix it on the
main branch, and go back to step 3 with the same version.

**A published release has a mistake.** Never replace its files, and never move its tag: people already have them, and their tools
have written down the checksums. Instead:

1. Write at the top of its text what is wrong, who is affected, and what they can do.
2. Fix it, with a test that finds the mistake, and release the next version in the same way. `CHANGELOG.md` says what was wrong.
3. If data can get lost, or if somebody can attack a program with it, also publish an advisory (Security, Advisories, New draft
   security advisory). Then the tools of the people who use the library tell them.

Only delete a published release if it contains something that nobody may have, such as a password. With immutable releases, its
version can't be used again.

## The nightly run

`nightly.yml` does the same as a rehearsal, except for what `ci/nights.py` leaves out, and with more work for the exhaustive tests.
It runs if the main branch has changed since the last night that passed. On Sundays it runs in any case, because every night has new
random numbers and GitHub's machines change. It is due at 2:41 UTC, but GitHub often starts such runs six hours late or more.
`ci/release/night.py` decides, and its summary says why. `ci/nights.py` lists what the nights leave out for now, and why. What
remains is about 60 jobs with 11 hours of work. A night takes about two hours, and uses at most 9 of the 20 machines that an account
gets at once for all of its repositories. The others stay free for whatever is pushed in the meantime.

If it fails, GitHub sends a mail, but only to one person: the one who has last changed the line with `cron` in `nightly.yml`, or has
turned the workflow on again. That person needs to have mails for workflows turned on (see above). Everybody else sees a red cross
beside the newest commit of the main branch. Nobody hears anything if the run never started. GitHub also turns off the schedule if
nothing happens in the repository for 60 days. So look at the list of runs now and then.

After a night that failed, the summary of the failed job says what went wrong and how to repeat it. As long as there is no new
commit, the next nights use the same random numbers. So a mistake in the library stays visible, while a problem that only a machine
had goes away.

## What protects a release

This library ends up in other people's programs. For each thing that somebody could try, this section says what stands in the way,
and what isn't covered.

**A pull request.** Its tests run with its own version of the workflows, but on fresh machines, with a token that can only read, and
without secrets. Its caches and artifacts are kept apart from those of the main branch. `repeat.yml` is the only workflow that runs
with more rights after somebody else's run. It takes only the number of that run, and doesn't check out or run anything from it.
*What isn't covered:* code that somebody merges. The tests find mistakes, but not a back door that is hidden well. Only people who
read the change can find that.

**A poisoned cache.** A job on the main branch can write files into GitHub's cache that later jobs read. The jobs that build, collect
and publish have `cache-mode: none`, so GitHub doesn't let them read or write any. *What isn't covered:* tests use caches. With a
poisoned one, a test could say that all is well when it isn't. It can't change a package.

**Something of somebody else.** Our workflows only use GitHub's own actions (`actions/...`) and, for the upload to crates.io, one
from the Rust project. Each is pinned to a commit, so that nobody can replace it afterward. But many tests run things that come from
elsewhere: images of other systems, compilers, engines for JavaScript. So they only start after the checksums of all packages are
written down. Before that, nothing runs but our own code and what comes from Rust and Ubuntu.

**A test that changes the packages.** Every job of a run can delete artifacts of the same run and put others in their place. But no
job can change the output of another one. So the job "Checksums" takes the checksum of all checksums as its output, called the seal,
and "Notes" and "Draft of the release" compare all files with it. The text gets a seal in the same way. *What isn't covered:* a test can
say that it has passed when it hasn't. What tests say gets into the text as plain words, without links, pictures or HTML.

**A machine that isn't what it should be.** If it is the one that builds a package, the package can have anything in it. But the same
commit and compiler make the same bytes, so anybody can build a package again (`ci/package.sh`) and compare its checksum with
`SHA256SUMS`. Two jobs do this every time, on a machine of another kind: "Same bytes" of `packages.yml` for some platforms, and
"same" of `bundles.yml` for all of its files. If it is the machine that makes the draft, it could publish something else, because
this job has permission to write. It is short, only runs for tags, doesn't build anything, and runs nothing but GitHub's own actions,
`gh`, and three of our scripts.

**A crate that isn't the one of the release.** crates.io only takes it from `crate.yml`, which only runs for tags, and compares the
crate with the one in the release before it uploads anything. In the end, it compares the checksum that crates.io shows. Besides
GitHub's own actions, it uses one from the Rust project, which gets the key. *What isn't covered:* until only trusted publishing is
allowed, an owner of the crate can upload anything from their own computer.

**A branch, tag or file with a clever name.** Names never become part of a script: workflows pass them on as environment variables,
and `ci/lint.sh` finds places where they don't. Only a tag can make a draft, only people who can write to the repository can push
one, and its name has to be exactly `v` and the version. `files.py` refuses packages with strange names in them.

**A tag that moves.** The last job checks that the tag still points to the commit that was built. After that, only the settings above
help.

**Somebody who can write to the repository**, or has the password of somebody who can. Nothing stops this person from releasing
something bad. But it can't happen without a trace: the provenance shows which commit and which workflow every file comes from, and
it is in a public log that nobody can delete, and that `gh attestation verify` looks into. Use two-factor authentication to log in.

**A bad compiler, or GitHub itself.** Rust's compiler comes from rustup, in a fixed version. If something is wrong with it, or with
GitHub's machines, nothing here notices.

`SHA256SUMS` alone only shows that a download is complete: whoever can change a file in a release can change that list, too.
`gh attestation verify` is the check that counts.

## Trying things out

    ci/release/test.py                                  # tests these scripts, with a made-up release and a made-up GitHub
    ci/lint.sh                                          # looks for mistakes in the workflows and scripts
    ci/release/crate.sh                                 # the crate, as crates.io would get it
    gh workflow run release.yml --ref BRANCH            # a rehearsal: everything but the last job
    gh workflow run release.yml --ref BRANCH -f only=x86_64-unknown-linux   # only some platforms, and only some of the tests
    gh workflow run nightly.yml --ref BRANCH -f work=1  # the same as a night, with less work
    gh workflow run repeat.yml -f run=NUMBER            # says whether the failed jobs of a run would be started again

The files of a rehearsal are in its artifact `release`, and its text is in the summary of the run.
