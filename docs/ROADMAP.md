# MeshPlex Roadmap

> Status: early development. This roadmap distinguishes implemented read-only foundations from planned system integration. A checkbox must not be closed based on design intent alone.

## Direction

Build a Rust-native control plane for choosing paths across independent overlay networks. MeshPlex observes overlays and selects routes for application service identities; it does not merge overlay protocols or claim to implement their transports.

## 1. Identity and signed service records
- [x] Derive ServiceId from canonical public-key bytes.
- [x] Define signed service advertisements with deterministic endpoint encoding and validity timestamps.
- [x] Filter stale advertisements and expose route-selection policies.
- [ ] Define and test key rotation, revocation, and identity migration.
- [ ] Specify trust policy separately from signature validity and endpoint reachability.

## 2. Overlay adapters
- [x] Read CJDNS NodeStore data.
- [x] Read Yggdrasil administration data through the documented Go, yggdrasil-rs, and Yggdrasil-ng adapters.
- [ ] Validate adapter behavior against supported upstream versions and malformed/stale input.
- [ ] Add capability/version detection and clear diagnostics for unavailable or incompatible adapters.
- [ ] Preserve read-only boundaries until write operations have explicit safety contracts.

## 3. Dynamic topology and route lifecycle
- [ ] Detect interface and address changes without requiring a daemon restart.
- [ ] Refresh route candidates when overlay peers, interfaces, or endpoint state changes.
- [ ] Re-evaluate listening capability and endpoint reachability after topology changes.
- [ ] Re-advertise updated service endpoints to configured discovery/trackers.
- [ ] Define expiry, withdrawal, and recovery behavior when an endpoint disappears.
- [ ] Test rapid churn, partial failures, duplicate events, and stale advertisements.

## 4. Route selection and system integration
- [ ] Define a platform abstraction for observing routes and applying host-route changes.
- [ ] Implement dry-run and read-only diagnostics before enabling route mutation.
- [ ] Add guarded route application, rollback, and recovery behavior.
- [ ] Define connection migration and interruption semantics before claiming seamless failover.
- [ ] Keep forwarding, gateway, VPN, and anonymity features out of scope unless separately specified.

## 5. Althea-compatible routing payments
- [ ] Specify the accounting model for paid routing and the trust boundary between measurement, settlement, and forwarding.
- [ ] Design support for both backhaul/provider routing and user-to-user routing.
- [ ] Define metering units, session identity, quote/acceptance flow, settlement lifecycle, dispute handling, and failure behavior.
- [ ] Prototype payment integration behind an optional interface; routing must remain understandable and testable without payment services.
- [ ] Add simulations and tests before enabling real-value settlement.

## 6. Portability and release targets
- [ ] Establish a target matrix for Linux, Windows, Android/Termux, ARM variants, and RISC-V.
- [ ] Investigate Redox on RISC-V as a distinct OS/architecture target; do not infer support from Linux RISC-V or other Redox builds.
- [ ] Track compile, link, test, and runtime evidence separately for every target.
- [ ] Add reproducible packaging and artifact checksums for supported releases.

## 7. Operations and observability
- [ ] Define daemon supervision, configuration format, and graceful shutdown.
- [ ] Add structured logs and diagnostics for adapters, topology events, route decisions, and advertisements.
- [ ] Provide a status command that explains why a candidate route was accepted or rejected.
- [ ] Document permissions and safety implications of any system-level integration.


## 8. Planned PR sequence (#6–#10)

The following PR numbers reserve the next architectural steps. They are planned work, not implemented capabilities. Each PR must preserve the boundaries above and link its tests and evidence before any checkbox is closed.

### PR #6 — Discovery provider API and trust policy
- [ ] Define an overlay-neutral discovery-provider contract for publishing, querying, and withdrawing service advertisements.
- [ ] Preserve source provenance, provider capabilities, timestamps, expiry, and transport-specific endpoint metadata.
- [ ] Keep signature validity, identity ownership, trust decisions, revocation, and reachability as separate concepts.
- [ ] Specify trust policies (explicitly trusted keys, allowlists, scoped trust, and opt-in first-use/TOFU where appropriate), key rotation, revocation, and ownership migration.
- [ ] Ensure that discovering an endpoint or verifying its signature does not automatically make the service trusted or reachable.
- [ ] Keep provider implementations optional and outside `meshplex-core` where practical.

### PR #7 — Local discovery with mDNS/DNS-SD
- [ ] Add an mDNS/DNS-SD provider implementing the PR #6 contract.
- [ ] Advertise and browse service types with bounded, versioned metadata and explicit endpoint mapping.
- [ ] Support IPv4/IPv6 addresses, interface scoping, TTL/expiry, graceful withdrawal, and duplicate-record handling.
- [ ] Treat LAN visibility as discovery evidence only; apply the PR #6 trust policy before use.
- [ ] Add local-network integration tests, including malformed records, interface changes, and unavailable multicast.

### PR #8 — Discovery cache and live updates
- [ ] Add a provider-independent cache with expiry, refresh, withdrawal, provenance, and bounded resource usage.
- [ ] Merge duplicate observations without erasing their source or trust state.
- [ ] Expose watch/stream updates so consumers can react to peer and service changes without polling or restarting.
- [ ] Define behavior for stale results, provider outages, clock skew, duplicate events, and rapid topology churn.
- [ ] Add deterministic tests for cache lifecycle, event ordering, and recovery.

### PR #9 — Distributed discovery and ZirohNeth interoperability
- [ ] Add a distributed discovery provider (DHT and/or rendezvous) behind the PR #6 contract; select the protocol only after interoperability and threat-model tests.
- [ ] Add an optional `zeronet-rs` adapter. Evaluate its current LAN/tracker discovery and `PeerAddr` model, then map only explicitly supported peer/endpoint metadata into MeshPlex candidates.
- [ ] Add an optional adapter for the Python `ZirohNeth` client, using a versioned and supervised local IPC boundary where needed rather than coupling Python internals into the MeshPlex core.
- [ ] Integrate with the existing `zirohneth-iroh-bridge` contract only for the capabilities it actually exposes (health, local `NodeAddr`, and blob transfer); do not mistake the local `NodeAddr` response for remote-peer discovery.
- [ ] Preserve source identity and provenance for tracker, DHT, LAN, peer-exchange, rendezvous, and Iroh-derived endpoint observations.
- [ ] Keep ZeroNet site addresses/keys, ZeroNet peer addresses, MeshPlex `ServiceId`, and Iroh `EndpointId`/`NodeAddr` distinct. Require an explicit, verifiable binding before associating them.
- [ ] Preserve ZeroNet content signatures and hashes in the ZeroNet client pipeline. MeshPlex discovery must not replace content verification, site authorization, or the ZeroNet transport protocol.
- [ ] Keep the integrations optional and capability-detected; unsupported or unavailable ZirohNeth components must degrade cleanly without breaking CJDNS, Yggdrasil, or other providers.
- [ ] Add cross-project interoperability tests and document the exact upstream revisions/protocol versions tested.

### PR #10 — Reachability engine and adaptive route choice
- [ ] Implement bounded, authenticated where appropriate, end-to-end service probes with explicit probe policy and timeouts.
- [ ] Distinguish discovered, routed, reachable, degraded, unreachable, and unknown states; never infer application reachability from peer discovery alone.
- [ ] Record timestamped latency, loss, failure, and probe provenance without fabricating unavailable metrics.
- [ ] Add hysteresis, stale-measurement handling, route-flap protection, and policy-aware candidate scoring.
- [ ] Support failover for new connections across available CJDNS, Yggdrasil, LAN, and ZirohNeth/Iroh-backed endpoints when verified.
- [ ] Document interruption semantics. Do not claim transparent migration of existing connections until a separate implementation and test suite prove it.
- [ ] Keep host-route mutation, forwarding, gateways, and privileged system integration opt-in and separately gated.

## 9. ZirohNeth integration boundaries

ZirohNeth support is a first-class interoperability goal, but it does not mean merging the projects or treating every planned ZirohNeth capability as already implemented.

- **`zeronet-rs`**: the current repository contains ZeroNet-oriented peer/site code, LAN and tracker discovery, a `Discovery` abstraction returning peers, and the `zirohneth-iroh-bridge` process. Its existing peer discovery and bridge APIs must be inspected and capability-detected by adapters; they are not automatically equivalent to MeshPlex service discovery.
- **`ZirohNeth`**: the current repository is a ZeroNet Conservancy-derived client/codebase, with a broader direction involving Iroh and decentralized coordination. Its architecture studies describe Iroh as an optional parallel transport and preserve existing ZeroNet content validation. Treat those studies as design guidance, not proof that every described feature is shipped.
- **Iroh bridge boundary**: the documented JSONL bridge exposes health, the local Iroh `NodeAddr`, blob import/fetch, and shutdown. A local `NodeAddr` can be endpoint metadata to advertise; it does not by itself enumerate remote peers. Blob transfer and content storage remain outside MeshPlex's routing-control responsibility.
- **Identity boundary**: never equate a ZeroNet site address, a ZeroNet peer address, an Iroh endpoint identity, and a MeshPlex `ServiceId`. Bind identities only through explicit, authenticated metadata with defined ownership and rotation rules.
- **Content boundary**: ZeroNet `content.json` signatures and legacy file hashes remain authoritative for ZeroNet content. Iroh transport success or blob hashes must not bypass the existing ZeroNet verification pipeline.
- **Dependency boundary**: `meshplex-core` remains protocol-neutral. Prefer optional adapter crates and versioned IPC over importing the ZeroNet/ZirohNeth application stack into the core.
- **Failure boundary**: ZirohNeth, trackers, DHT, Iroh, or relay unavailability must not disable other MeshPlex providers. Record which source produced each candidate and why it was accepted or rejected.

Reference repositories and design material:
- [Floflis/zeronet-rs](https://github.com/Floflis/zeronet-rs)
- [Floflis/ZirohNeth](https://github.com/Floflis/ZirohNeth)
- [Iroh-in-parallel-with-ZeroNet study](https://github.com/Floflis/ZirohNeth/blob/main/studies/IROH-PARALLEL-ZERONET.md)
- [ZirohNeth Rust migration audit](https://github.com/Floflis/ZirohNeth/blob/main/studies/RUST-MIGRATION-AUDIT.md)


## Completion policy

Each completed task must link to its PR, commit, and evidence of tests or platform validation. Keep implemented, experimental, and planned capabilities visibly separate. Do not close a checkbox merely because an adapter compiles or a design document exists.
