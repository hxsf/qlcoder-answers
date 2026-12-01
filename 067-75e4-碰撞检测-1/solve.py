"""Event-driven elastic collisions of equal disks in a square box."""

from decimal import Decimal, localcontext
from itertools import combinations


def simulate(seconds=600, precision=60):
    with localcontext() as context:
        context.prec = precision
        coordinates = [[Decimal(10 * n), Decimal(10 * n)] for n in range(1, 10)]
        velocities = []
        for n in range(1, 10):
            sign = 1 if n <= 5 else -1
            velocities.append([Decimal(sign * (2 * n - 1)), Decimal(sign * 2 * n)])
        remaining = Decimal(seconds)
        while remaining > 0:
            dt = remaining
            events = []

            def consider(time, event):
                nonlocal dt, events
                if 0 <= time < dt:
                    dt, events = time, [event]
                elif time == dt:
                    events.append(event)

            for i, (position, velocity) in enumerate(zip(coordinates, velocities)):
                for axis, speed in enumerate(velocity):
                    if speed:
                        wall = 995 if speed > 0 else 5
                        consider((wall - position[axis]) / speed, ("wall", i, axis))
            for i, j in combinations(range(len(coordinates)), 2):
                dx, dy = (coordinates[j][k] - coordinates[i][k] for k in (0, 1))
                vx, vy = (velocities[j][k] - velocities[i][k] for k in (0, 1))
                dot = dx * vx + dy * vy
                if dot >= 0:
                    continue
                speed2 = vx * vx + vy * vy
                gap = dx * dx + dy * dy - 100
                discriminant = dot * dot - speed2 * gap
                if discriminant > 0:
                    consider(gap / (-dot + discriminant.sqrt()), ("pair", i, j))

            for position, velocity in zip(coordinates, velocities):
                for axis in (0, 1):
                    position[axis] += velocity[axis] * dt
            remaining -= dt
            for kind, i, j in events:
                if kind == "wall":
                    velocities[i][j] = -velocities[i][j]
                else:
                    dx, dy = (coordinates[j][k] - coordinates[i][k] for k in (0, 1))
                    vx, vy = (velocities[j][k] - velocities[i][k] for k in (0, 1))
                    factor = (vx * dx + vy * dy) / (dx * dx + dy * dy)
                    for axis, impulse in enumerate((factor * dx, factor * dy)):
                        velocities[i][axis] += impulse
                        velocities[j][axis] -= impulse
        return coordinates[0]


if __name__ == "__main__":
    print(",".join(f"{value:.3f}" for value in simulate()))
