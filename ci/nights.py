"""nights.py - what the nightly runs leave out for now, and why. A release, a rehearsal of one, and a run of a single workflow have
all of it. The scripts that choose the jobs ask for this: run.py for the systems, the emulators and the exhaustive tests, and
performance/plan.py. Started as a program, this prints the list for the summary of the night."""
import os

BY_HAND = "are being tried by hand first"
# The name of a job, of a virtual machine, of a platform in emulators/platforms.txt, or "JOB: title of a step" in exhaustive/run.py,
# and the reason
LEFT_OUT = {
    # exhaustive/run.py
    **dict.fromkeys("""random-x86_64 random-arm64 random-mac random-windows random-windows-arm64 disk-x86_64 disk-arm64
        fuzz-decompress-x86_64 fuzz-decompress-arm64 fuzz-compress-x86_64 fuzz-compress-arm64 sanitizers-x86_64 sanitizers-arm64
        valgrind-x86_64-1 valgrind-x86_64-2 valgrind-arm64-1 valgrind-arm64-2 limits-x86_64 limits-arm64 mutants-x86_64 mutants-arm64
        avx512""".split(), BY_HAND),
    # performance/plan.py
    **dict.fromkeys("""compare-mac others-x86_64 others-x86_64-new others-aarch64 others-mac others-mac-x86_64 others-windows
        others-sizes-x86_64 others-sizes-aarch64""".split(), BY_HAND),
}


def left_out(*names):
    """Whether this is a nightly run, and one of these is in the list"""
    return os.environ.get("GITHUB_WORKFLOW") == "Nightly" and any(name in LEFT_OUT for name in names)


if __name__ == "__main__":
    for why in dict.fromkeys(LEFT_OUT.values()):
        print("Left out for now: " + ", ".join(name for name, reason in LEFT_OUT.items() if reason == why) + f". They {why}.\n")
