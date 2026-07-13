# Platform entrypoint checklist

For each public or privileged entrypoint:

- [ ] Exact caller/authentication proved.
- [ ] Caller is authorized for this state object/action.
- [ ] Every supplied account/object has identity, owner/provenance and type checks.
- [ ] Relationships between accounts/assets/roles are checked.
- [ ] Inputs have explicit unit, range, decimal and length bounds.
- [ ] Replay/nonces/deadlines/domain are correct.
- [ ] State-machine transition is allowed once.
- [ ] Arithmetic uses correct width/order/rounding.
- [ ] External target and forwarded authority are bounded.
- [ ] State before and after external/async call is valid.
- [ ] Failure/panic/callback/timeout behavior preserves or compensates state.
- [ ] Loops, allocation, storage, messages and resource cost are bounded.
- [ ] Events/results match committed state.
- [ ] Upgrade/migration/initialization assumptions hold.
- [ ] Exploit test and benign regression exist for every proven bug.

