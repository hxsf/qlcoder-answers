from pathlib import Path


def count_components(user_count, friendships):
    parent = list(range(user_count + 1))
    size = [1] * (user_count + 1)
    components = user_count

    def root(user):
        while parent[user] != user:
            parent[user] = parent[parent[user]]
            user = parent[user]
        return user

    for line in friendships:
        a, b = map(int, line.split())
        a, b = root(a), root(b)
        if a == b:
            continue
        if size[a] < size[b]:
            a, b = b, a
        parent[b] = a
        size[a] += size[b]
        components -= 1
    return components


if __name__ == "__main__":
    with Path(__file__).with_name("question").joinpath("144341511030664.txt").open() as friendships:
        print(count_components(100_000, friendships))
