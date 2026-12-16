"""An ordinary Python test for the bounded comparison in the PDD example."""


def matches(a, b):
    return a == b


def operator(a, b):
    return matches(a, b)


def service(a, b):
    return matches(a, b)


for left in range(256):
    for right in range(256):
        for entry in (operator, service):
            if entry(left, right) is not (left == right):
                print(f"Wrong result for {left} and {right}")
                raise SystemExit(1)
print("65536 pairs checked on both paths")
