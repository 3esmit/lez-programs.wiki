# References

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Validation and references](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#validation-and-references) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

Behavioral references point to the implementation of LEZ `v0.4.0-rc3` at `bafd07be0701398f9bc435f73ab05e9a7936c301`. Use the [release tag][release-tag] to identify the revision. The source index covers the executor, circuit, validator, loader, and wallet.

| Topic | Primary references |
|---|---|
| Accounts and actors | [State and actor types][actors-guide], [types][account-code] |
| Handler contract | [Handler API][messages-guide], [input and response types][input-code], [input echo][echo-guide] |
| Ordering and reentry | [Transition processing][transition-code], [message scheduling][scheduling-code], [tests][execution-tests] |
| Sender and authority | [Authority calculation][authorization-guide], [root provenance][root-code], [sender presentation][sender-code], [authorization calculation][authorization-code] |
| Transactions and failures | [Transaction processing][transactions-guide], [settlement][settlement-code], [charged failure][charged-failure-code], [validity windows][validity-code] |
| Private execution | [Hybrid validation][hybrid-code], [boundary handling][boundary-code], [privacy disclosure][privacy-guide] |
| Private mailbox | [Message witness and spend][private-guide], [publication validation][publication-code], [async contract][async-code] |
| Deployment and compatibility | [Program loader][programs-guide], [program header][header-code], [Borsh specification][borsh-spec] |
| Events and resources | [Event types][events-guide], [private event mode][private-events-code], [public event mode][public-events-code], [public metering][budget-code] |

References to other actor systems explain which assumptions do not transfer to LEZ. They provide background, not LEZ execution specifications. [Erlang][erlang], [Pekko][pekko], [Orleans][orleans], [Actix][actix], [NI Message:Do][ni-message].

## Sources by topic

- [Release history][releases]
- [Version policy][version-policy]
- [Actor model][actors-guide]
- [Deployment and upgrades][programs-guide]
- [Execution engine][execution-full]
- [Messages and handlers][messages-guide]
- [Erlang processes][erlang]
- [Pekko actor model][pekko]
- [Orleans scheduling][orleans]
- [Actix context][actix]
- [Input and response types][input-code]
- [Root construction][root-code]
- [Entrypoint code][entrypoint-code]
- [Input echo][echo-guide]
- [Transition processing][transition-code]
- [Authority calculation][authorization-guide]
- [Scheduling code][scheduling-code]
- [Work stack and traversal][execution-code]
- [Transactions][transactions-guide]
- [Publication validation][publication-code]
- [Boundary replay][boundary-code]
- [Grant filtering][private-grant-filter-code]
- [Private grant restoration][private-grants-code]
- [Hybrid validation][hybrid-code]
- [Published transaction fields][privacy-guide]
- [Private message witness and spend][private-guide]
- [Admission code][admission-code]
- [Sender presentation code][sender-code]
- [Authorization calculation][authorization-code]
- [Async authority reset][async-auth-code]
- [Charged failure behavior][charged-failure-code]
- [Settlement output][settlement-code]
- [Delayed delivery contract][async-code]
- [Validity window types][validity-code]
- [NI Message:Do][ni-message]
- [Private event mode][private-events-code]
- [Public event mode][public-events-code]
- [Event visibility][events-guide]
- [Public metering][budget-code]
- [Account types][account-code]
- [Execution tests][execution-tests]
- [Program header][header-code]
- [Borsh specification][borsh-spec]

### Release candidate changes and examples

- [Public actor declarations][public-context], [account evidence][account-evidence], [backend admission][public-admission], and [PDA family binding][pda-family].
- [Entry order][entry-order], [private claim witnesses][claim-inputs], [claim proof][claim-spend], and [replay rejection][claim-replay].
- [Private receiver options][wallet-receive], [wallet selection for native credits][wallet-sweep], [recipient addresses][recipient-address], and [message sealing][sealed-message].
- [Placement rules][placement-checks], [proof image claims][proof-images], and [private handler receipt verification][private-receipt].
- [Fee-only authority][fee-entry-code], [public fee information in the private proof][fee-disclosure], [fee fallback][fee-fallback], and [cycle charge on failure][failure-charge].
- [Guest entrypoint][guest-entry], [loader entries][loader-entry], [loader constraints][loader-update], [deployed image lookup][loader-lookup], and [loader charge][loader-charge].
- [Wallet dry-run report][wallet-report].

## Historical reading

The original study used prose from the `616256b9` snapshot. The rc3 source links above support the current behavioral claims. These earlier guides provide background on [actors](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/actors.md), [messages](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/messages.md), and [private accounts](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/private-accounts.md).

## Related pages

- [LEZ model and version scope](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview)
- [Capabilities and remaining gaps](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Capabilities-And-Gaps)

---

[Previous: Protocol validation](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Protocol-Validation) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide)

[release-tag]: https://github.com/logos-blockchain/logos-execution-zone/releases/tag/v0.4.0-rc3
[actors-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/account.rs#L126-L211
[account-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/account.rs#L126-L211
[messages-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L300-L503
[input-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L371-L469
[echo-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1305-L1328
[transition-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1286-L1348
[scheduling-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1349-L1403
[execution-tests]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state/tests.rs
[authorization-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1431-L1469
[root-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1066-L1144
[sender-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1406-L1428
[authorization-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1431-L1469
[transactions-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L227-L300
[settlement-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L571-L613
[charged-failure-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L132-L192
[validity-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L591-L628
[hybrid-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L317-L472
[boundary-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L833-L977
[privacy-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L470-L515
[private-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L179-L249
[publication-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L559-L569
[async-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L324-L339
[programs-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/programs/program_loader/core/src/lib.rs#L89-L158
[header-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L513-L536
[borsh-spec]: https://borsh.io/
[events-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L727-L746
[private-events-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L748-L757
[public-events-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L875-L887
[budget-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L104-L129
[erlang]: https://www.erlang.org/doc/system/ref_man_processes.html
[pekko]: https://pekko.apache.org/docs/pekko/current/typed/guide/actors-intro.html
[orleans]: https://learn.microsoft.com/en-us/dotnet/orleans/grains/request-scheduling
[actix]: https://actix.rs/docs/actix/context/
[ni-message]: https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/actorframework/message/do-vi.html
[releases]: https://github.com/logos-blockchain/logos-execution-zone/releases
[version-policy]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/README.md#L77-L84
[execution-full]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs
[entrypoint-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L751-L778
[execution-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L407-L425
[private-grant-filter-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1266-L1284
[private-grants-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L713-L742
[admission-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1190-L1210
[async-auth-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1372-L1402
[public-context]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L46-L68
[account-evidence]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/transaction_message.rs#L14-L41
[public-admission]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/public_backend.rs#L104-L107
[pda-family]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1516-L1546
[entry-order]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1066-L1108
[claim-inputs]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L179-L190
[claim-spend]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/privacy_preserving_circuit/src/main.rs#L67-L94
[claim-replay]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/state/tests/pending_messages.rs#L1139-L1182
[wallet-receive]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L2410-L2479
[wallet-sweep]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L1991-L2058
[recipient-address]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/recovery.rs#L16-L54
[sealed-message]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/sealing.rs#L15-L65
[placement-checks]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1162-L1186
[proof-images]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L35-L105
[private-receipt]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/privacy_preserving_circuit/src/private_backend.rs#L59-L79
[fee-entry-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state/tests.rs#L1674-L1710
[fee-disclosure]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L148-L176
[fee-fallback]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L403-L474
[failure-charge]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L500-L512
[guest-entry]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L14-L33
[loader-entry]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L526-L572
[loader-update]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/programs/program_loader/core/src/lib.rs#L125-L152
[loader-lookup]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L789-L825
[loader-charge]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L512-L536
[wallet-report]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L2269-L2309
