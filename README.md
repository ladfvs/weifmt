# weifmt

Wei values are integers. Ether displays are decimals. This CLI keeps the conversion in integer space so balances and test vectors never pick up float drift.

## Behavior

- Input is a base-10 wei integer; output is an ether string with up to 18 decimal places.
- Trailing fraction zeros are removed, so whole values print without a decimal point.
- No rounding: the formatter splits on 10^18 and trims the fractional side.
- Bare lines and `label=wei` records are accepted on stdin.
- Labels are copied through unchanged; empty labels are rejected.
- Blank lines and `#` comments are skipped in stdin mode.
- Signs, spaces inside the number, decimal points, and underscores are rejected.
- Values above `u128::MAX` fail with exit code 2.

## Usage

```sh
cargo run --quiet -- 1234500000000000000
# 1.2345
```

Batch stdin, useful for DNS-style record inventories:

```sh
printf 'dns-a=1000000000000000000\ndns-aaaa=1234500000000000000\n' | cargo run --quiet
# dns-a 1
# dns-aaaa 1.2345
```

## Edge cases

- `0` formats as `0`.
- `1` formats as `0.000000000000000001`.
- A label with no amount is an error, not an empty balance.
- stdin mode stops on the first malformed record and reports the source line.

## Tests

```sh
cargo test
```

No dependencies, no build script, no floating point.
