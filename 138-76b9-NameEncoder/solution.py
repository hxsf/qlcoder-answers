def encode(num):
    digits = str(num)
    return f"{len(digits):02d}{digits}"


def decode(code):
    return int(code[2:])


if __name__ == "__main__":
    value = encode(123456)
    print(value, decode(value))
