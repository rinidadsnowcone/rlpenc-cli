# rlpenc-cli

RLP encoder for nested byte arrays. Input is a comma-separated list of hex byte strings; brackets create nested lists.

```
cargo run --quiet -- '0x01,[0x02,0x03]'
# 0xc401c20203
```

`cargo test` runs the inline unit tests.
