from array import array
from math import log2
from pathlib import Path
from subprocess import check_output
import sys

RATE = 8000
NOTE_NAMES = "c c# d d# e f f# g g# a a# b".split()


def note(samples):
    # A plucked piano string repeats after one fundamental period. Search 65–730 Hz.
    values = samples.tolist()
    correlations = {}
    for lag in range(10, 125):
        correlations[lag] = sum(a * b for a, b in zip(values, values[lag:]))
    peaks = [lag for lag in range(11, 124)
             if correlations[lag - 1] < correlations[lag] >= correlations[lag + 1]]
    threshold = 0.92 * max(correlations[lag] for lag in peaks)
    period = next(lag for lag in peaks if correlations[lag] >= threshold)
    midi = round(69 + 12 * log2((RATE / period) / 440))
    return NOTE_NAMES[midi % 12]


audio_file = Path(__file__).parent / "question" / "145425353234642.mp3"
raw = check_output(["ffmpeg", "-v", "error", "-i", audio_file, "-f", "s16le",
                    "-ar", str(RATE), "-ac", "1", "-"])
samples = array("h")
samples.frombytes(raw)
if sys.byteorder != "little":
    samples.byteswap()

notes = []
for i in range(12):
    start = round((0.22 + 0.8 * i) * RATE)
    notes.append(note(samples[start:start + RATE // 4]))
print("".join(notes))
