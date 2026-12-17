"""A toy partial-state recall mechanism, not a model of cognition."""
import sys


def recall(current, remembered, scope):
    return (current & ~scope) | (remembered & scope)


def oracle(current, remembered, scope):
    current_bits = f"{current:05b}"
    remembered_bits = f"{remembered:05b}"
    result = "".join(
        old if in_scope == "1" else now
        for now, old, in_scope in zip(current_bits, remembered_bits, f"{scope:05b}")
    )
    return int(result, 2)


def main():
    if sys.argv[1:] == ["--test"]:
        for current in range(32):
            for remembered in range(32):
                for scope in range(32):
                    assert recall(current, remembered, scope) == oracle(
                        current, remembered, scope)
        print("32768 recall comparisons passed")
    else:
        current = 0b10001
        first = recall(current, 0b00110, 0b00111)
        second = recall(first, 0b01000, 0b01100)
        for label, state in [("initial", current), ("cue A", first), ("cue B", second)]:
            print(f"{label}: {state:05b}")


if __name__ == "__main__":
    main()
