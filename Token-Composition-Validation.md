# Token composition validation

> **Version scope.** The four branch totals and ten snapshot totals below come from LEZ `616256b9`. The rc3 runs use different sources and test suites. [Evidence by revision](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence) · [Token experiments on rc3](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments)

The prototypes were validated with real zkVM guests in development mode. These runs did not generate production proofs or establish performance improvements. The totals include shared tests repeated across branches.

## Reorganized branches

All four branches passed Rust and TOML formatting, workspace and guest Clippy, unit and integration tests, and Token and NFT IDL comparison.

| Branch | Commit | Unit tests | Integration tests | Total |
| --- | --- | ---: | ---: | ---: |
| [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition) | [`6ccf1f0b`](https://github.com/3esmit/lez-programs/commit/6ccf1f0b796850759ec8238f9fa066a82e406cd8) | 157 | 168 | 325 |
| [examples/token-atomic-callback](https://github.com/3esmit/lez-programs/tree/examples/token-atomic-callback) | [`71357ea3`](https://github.com/3esmit/lez-programs/commit/71357ea38b0e43298496c96a3a2ad2f0bac1c02a) | 157 | 178 | 335 |
| [examples/token-conditional-commands](https://github.com/3esmit/lez-programs/tree/examples/token-conditional-commands) | [`c12fcc2d`](https://github.com/3esmit/lez-programs/commit/c12fcc2db45f76e180fc2710dc7262f34489cb02) | 157 | 192 | 349 |
| [examples/token-batch-permissions](https://github.com/3esmit/lez-programs/tree/examples/token-batch-permissions) | [`37b0626b`](https://github.com/3esmit/lez-programs/commit/37b0626bbf2c60763887617bb17e73118912f4ed) | 157 | 182 | 339 |

## Original prototypes

The original branches remain available at their validated commits.

| Branch | Commit | Tests passed |
| --- | --- | ---: |
| [feat/token-atomic-callback](https://github.com/3esmit/lez-programs/tree/feat/token-atomic-callback) | [`f979fc22`](https://github.com/3esmit/lez-programs/commit/f979fc221580f859af41263a1ec9084e54a29f69) | 191 |
| [feat/token-actor-workflow](https://github.com/3esmit/lez-programs/tree/feat/token-actor-workflow) | [`1f4a64d4`](https://github.com/3esmit/lez-programs/commit/1f4a64d434474aa60d6a95873ca96bb5be3a3d0a) | 189 |
| [feat/token-composition-examples](https://github.com/3esmit/lez-programs/tree/feat/token-composition-examples) | [`21621370`](https://github.com/3esmit/lez-programs/commit/216213702c5f732fbf7ee2cd306972fde88d20c7) | 199 |
| [feat/token-batch-permissions](https://github.com/3esmit/lez-programs/tree/feat/token-batch-permissions) | [`06e45dd8`](https://github.com/3esmit/lez-programs/commit/06e45dd89c175d590881feb8573cf0f6e7b593a1) | 195 |
| [feat/token-candidate-plans](https://github.com/3esmit/lez-programs/tree/feat/token-candidate-plans) | [`30d39bc5`](https://github.com/3esmit/lez-programs/commit/30d39bc53ef5cf704bb63ac8ac45fee90fa3c625) | 202 |
| [feat/token-conditional-commands](https://github.com/3esmit/lez-programs/tree/feat/token-conditional-commands) | [`b881f4de`](https://github.com/3esmit/lez-programs/commit/b881f4deb6539727567f225acf72e4076e42dbe6) | 205 |
| [feat/token-bounded-policy](https://github.com/3esmit/lez-programs/tree/feat/token-bounded-policy) | [`b4d48719`](https://github.com/3esmit/lez-programs/commit/b4d48719846724c14e4fe3dcf6777b1d15a7c4d9) | 209 |
| [feat/token-script-coordinator](https://github.com/3esmit/lez-programs/tree/feat/token-script-coordinator) | [`e9e928f6`](https://github.com/3esmit/lez-programs/commit/e9e928f638c6de68b6271bc37094cbbfce9cb193) | 201 |
| [feat/token-internal-ledger](https://github.com/3esmit/lez-programs/tree/feat/token-internal-ledger) | [`43232efe`](https://github.com/3esmit/lez-programs/commit/43232efebb8c9620744046b265ccbebd74a33d00) | 207 |
| [feat/token-operation-receipts](https://github.com/3esmit/lez-programs/tree/feat/token-operation-receipts) | [`90dadef2`](https://github.com/3esmit/lez-programs/commit/90dadef2790a9f800814adac443c7197cba4dcfd) | 204 |

[LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
