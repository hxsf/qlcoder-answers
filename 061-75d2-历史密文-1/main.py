from pathlib import Path
from string import ascii_lowercase, ascii_uppercase


def crack_transposition(cipher, width):
    rows, extra = divmod(len(cipher), width)
    columns = []
    start = 0
    for column in range(width):
        end = start + rows + (column < extra)
        columns.append(cipher[start:end])
        start = end
    return "".join(columns[i % width][i // width] for i in range(len(cipher)))


if __name__ == "__main__":
    cipher = (Path(__file__).parent / "question/cipher.txt").read_text().rstrip("\n")
    rotated = crack_transposition(cipher, 5)
    alphabet = ascii_lowercase + ascii_uppercase
    shift = 6
    plain = "".join(letters[-shift:] + letters[:-shift]
                    for letters in (ascii_lowercase, ascii_uppercase))
    print(rotated.translate(str.maketrans(alphabet, plain)))
