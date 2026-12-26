#!/usr/bin/env python3
"""dna.py DIR         downloads a little sequencing data for the benchmark, 12 MB in all, and makes 4 MiB of each kind of it in DIR/dna:

hiseq.fastq    NA12878 of the 1000 Genomes Project, Illumina HiSeq (SRR622461): 38 different quality values
novaseq.fastq  HG002 of Genome in a Bottle, Illumina NovaSeq, published by Google: four quality values
aligned.bam    NA12878 of the 1000 Genomes Project, reads on chromosome 20: the records of a BAM file, without its compression

dna.py table RAW  shows what 'cpus.sh dna' printed, as tables in Markdown

These two people's genomes are reference samples, and public. Only the start of each file gets downloaded, and a checksum says whether it is what it should be.
"""
import collections, hashlib, http.client, pathlib, statistics, sys, time, urllib.request, zlib

NA12878 = "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/phase3/data/NA12878"
HG002 = "https://storage.googleapis.com/brain-genomics-public/research/sequencing/fastq/novaseq/wgs_pcr_free/30x"
SIZE = 4 << 20
SKIP = 1 << 20  # the start of a run or of a chromosome isn't like the rest
FILES = {
    "hiseq.fastq": (f"{NA12878}/sequence_read/SRR622461_1.filt.fastq.gz", "709f5546ef410ede76f5d30503ba921e942e8bbef12b61fda0a4f7e5ced62fa4"),
    "novaseq.fastq": (f"{HG002}/HG002.novaseq.pcr-free.30x.R1.fastq.gz", "50e0fb50d319a5475b37e747c1760c74968bdc827d03ed5bb211714918915526"),
    "aligned.bam": (f"{NA12878}/alignment/NA12878.chrom20.ILLUMINA.bwa.CEU.low_coverage.20121211.bam", "53c71e46b57cfffe371f14df28f41db79abf23f9aeb884b8a37f553899c0116b"),
}


def unpacked(data):
    """What is in the gzip members at the start of a file"""
    out = bytearray()
    while data and len(out) < SKIP + SIZE:
        member = zlib.decompressobj(31)
        out += member.decompress(data)
        data = member.unused_data
    return bytes(out[SKIP : SKIP + SIZE])


def table(raw):
    times, sizes = collections.defaultdict(list), {}
    for line in open(raw):
        r = line.rstrip("\n").split("\t")
        if r[0] in ("nc", "nd"):
            if r[12] == "FAILED":
                sys.exit(f"dna.py: wrong output: {line}")
            key = r[0], r[7], int(r[8]), r[6], r[4], int(r[5])
            times[key].append(float(r[12]))
            sizes[key] = int(r[10]), int(r[11])
    if not times:
        sys.exit(f"dna.py: no numbers in {raw}")
    speed = {key: 1000 * sizes[key][0] / statistics.median(times[key]) for key in times}
    print("Compression in blocks of 65,280 bytes, beside the fastest other library whose output is as small:\n")
    print("| Data | Level | MB/s | Ratio | Other | MB/s | Ratio | Times as fast |\n|---|--:|--:|--:|---|--:|--:|--:|")
    ratio = {key: a / b for key, (a, b) in sizes.items()}
    for key in (k for k in speed if k[0] == "nc" and k[4] == "zmash"):
        # 0.1% more is as small, as everywhere in these results
        others = [k for k in speed if k[:4] == key[:4] and k[4] != "zmash" and ratio[k] * 1.001 >= ratio[key]]
        best = max(others, key=speed.get, default=None)
        end = f"{best[4]} -{best[5]} | {speed[best]:.0f} | {ratio[best]:.2f} | {speed[key] / speed[best]:.2f}" if best else "none is as small | | | "
        print(f"| {key[1]} | {key[5]} | {speed[key]:.0f} | {ratio[key]:.2f} | {end} |")
    print("\nDecompression, beside the fastest other library:\n")
    print("| Data | In | From | MB/s | Other | MB/s | Times as fast |\n|---|---|---|--:|---|--:|--:|")
    for key in (k for k in speed if k[0] == "nd" and k[4] == "zmash"):
        best = max((k for k in speed if k[:4] == key[:4] and k[4] != "zmash"), key=speed.get)
        print(f"| {key[1]} | {'blocks' if key[2] else 'one piece'} | {key[3]} | {speed[key]:.0f} | {best[4]} | {speed[best]:.0f} | {speed[key] / speed[best]:.2f} |")


def main():
    if len(sys.argv) == 3 and sys.argv[1] == "table":
        return table(sys.argv[2])
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    folder = pathlib.Path(sys.argv[1]) / "dna"
    folder.mkdir(parents=True, exist_ok=True)
    for name, (url, sha) in FILES.items():
        if (folder / name).exists() and hashlib.sha256((folder / name).read_bytes()).hexdigest() == sha:
            continue
        ask = urllib.request.Request(url, headers={"Range": f"bytes=0-{SIZE - 1}"})
        for wait in 1, 3, 9, 0:
            try:
                with urllib.request.urlopen(ask, timeout=30) as answer:
                    data = answer.read(SIZE)
                if len(data) < SIZE:
                    raise OSError("it ended early")
                break
            except (OSError, http.client.HTTPException) as e:
                print(f"{url}: {e}", file=sys.stderr)
                if not wait:
                    sys.exit(f"{name} can't be downloaded.")
                time.sleep(wait)
        content = unpacked(data)
        if len(content) != SIZE or hashlib.sha256(content).hexdigest() != sha:
            sys.exit(f"{name} isn't what it should be: {len(content)} bytes, {hashlib.sha256(content).hexdigest()}")
        (folder / name).write_bytes(content)


main()
