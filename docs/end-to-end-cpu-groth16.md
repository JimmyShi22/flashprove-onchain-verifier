# End-to-end CPU Groth16 proof and local on-chain verification

**Status: completed (step9).** On 2026-12-02/03 the accepted FlashProve example was proved end to
end with SP1 6.10.0 and circuit v6.1.0 in **CPU Groth16** mode. The actual proof source commit was
**`5d1afd74a6537473b8ee252398cf15be2da7a110`**. The resulting bundle was verified on a local
Anvil chain by the official `sp1-contracts` v6.1.0 Groth16 verifier, `FlashProveZKVerifier`, and
`ExampleAgentVerifier`.

The proof was accepted (`verdict=YES`, `call_status=0`), the valid call emitted `valid=true`, and
`usedTasks` changed to `true`. Tampered proof bytes, tampered public values, and a repeat of the
same task were rejected. All chain work was local; no testnet or mainnet deployment was made.

This page is the public report for that run and a source-build reproduction guide. It does not
claim that a rebuild always produces the same guest ELF bytes. Published release assets predate
this identity and are not this run's ELF or proof; see §10.

## 1. Result at a glance

| Item | Recorded value |
|---|---|
| Proof system | SP1 6.10.0, circuit v6.1.0, Groth16 |
| Backend | CPU (`--mode cpu --proof-mode groth16`) |
| Verdict / call status | `YES` / `0` |
| Commitment ID | `0x79a5a2bc7a469b40df73dedf40abeb740671e8ae8077738bd3743897aeb22183` |
| Input digest | `0xe0ea24c85e2fe7e6458b8d574aa429bb0e9e7ce0a25b6efc605e4afbd3294392` |
| Output hash | `0x0af488bb91e0d3b3b645a7f44f990968e50312a40ff4c88b0d606283e9b4ec43` |
| `proof.bin` | 1,822 B |
| `proof.bytes` / public values / bundle | 356 B / 128 B / 640 B |
| Proof command window | 2026-12-02T13:09:37Z to 2026-12-03T21:08:29Z |
| Internal `proof_seconds` | 115,111.714964549 s (31 h 58 min 31.7 s) |
| Host-exec cycles | 27,031,247,070 (measured by `host-exec`) |
| Local chain result | valid bundle accepted, `usedTasks=true`; tamper and repeat rejected |

The command window includes setup/startup outside the reported `proof_seconds`; the two figures
describe different intervals and are not added together.

## 2. Identity: source, ELF, vkey, inputs

### 2.1 Source

The proof ran from source commit **`5d1afd74a6537473b8ee252398cf15be2da7a110`**. The documentation
change itself is based on a later main commit; that later commit does not change the identity or
the three target documents.

### 2.2 Guest identity

| Field | Value |
|---|---|
| Guest ELF size | **12,241,992 bytes** |
| Guest ELF SHA-256 | **`997a0f1090e00dc68cf22d0e908bffeb17c740ef8230255a1de5e9726987cac0`** |
| Program vkey (`bytes32`) | **`0x00b7a890fd9e87e628a3e61afcf69513c75e084c8b685693477678d7bec59e50`** |
| SP1 SDK / circuit | 6.10.0 / v6.1.0 |
| Input digest | `0xe0ea24c85e2fe7e6458b8d574aa429bb0e9e7ce0a25b6efc605e4afbd3294392` |
| Guest cycles | 27,031,247,070 (measured by `host-exec`) |
| Public values | 128 B FPV1 block; verdict `YES`, call status `0` |

The guest commits exactly the 128-byte FPV1 block as its public values. The same 128 bytes are the
`pv.bin` file and the first 128 bytes of the earlier, larger public-values encoding. The input
digest and commitment ID are unchanged across the earlier accepted input and this run; the proof
identity changed because the guest ELF and its vkey changed.

The accepted proof used an independent frozen step9 configuration (`6c348aea…`) and vkey record
(`7ab44a04…`). The repository's committed `config/flashprove.json` and `config/vkey.json` are
**not** this identity and are not rewritten by this record. Reproduction creates a temporary
config and record as described in §4; it must not overwrite the committed record to make a stale
ELF appear to match.

### 2.3 How the ELF was obtained

The ELF was built with the official SP1 Docker path, not by a host-native build:

```sh
(
cd "$ROOT/zkvm-prover"
cargo prove build --docker --locked \
  --workspace-directory "$ROOT" \
  -p guest --binaries guest \
  --rustflags="-Cllvm-args=-inline-threshold=1000"
)
cd "$ROOT"
```

Observed build environment:

| Item | Value |
|---|---|
| Image | `ghcr.io/succinctlabs/sp1:v6.10.0` |
| Guest rustc | 1.96.0-dev (SP1 toolchain inside the Docker image) |
| Host rustc / cargo | 1.100.0 (`0ef1bc386` / `3acc79c0c`) |
| `sp1-cli` | 6.10.0 |
| Build result | ELF 12,241,992 B, SHA-256 `997a0f10…cac0` |

The guest dependency fetch used a trusted crates mirror with HTTP/2 multiplexing disabled and an
offline cache; the SP1 toolchain and guest compiler were unchanged. The two lock files were
unchanged:

- `zkvm-prover/Cargo.lock`: `651fbc8e7a42283da434d34f4b89c5ad3a854058e762f27b366e6f97e42d62eb`
- `rust-verifier/Cargo.lock`: `67614726c1c1efbf59b7bba3b5855e1f115044a01c575d95410f684cde237252`

**Reproducibility boundary.** The command and environment above are the provenance of this
artifact. This report does not claim byte-for-byte rebuild determinism. Use the recorded ELF when
reproducing this exact proof. If a rebuild produces a different hash, treat it as a new program
identity: generate a new vkey and bind a new deployment; do not reuse this proof.

## 3. Requirements

The recorded run used a Linux x86-64 machine with 64 vCPUs, 495 GiB usable RAM
(`MemTotal=519,390,536 KiB`), a 2 TiB disk, and no GPU. CPU Groth16 does not use CUDA. Required
tools:

- Rust host toolchain 1.100.0 and Cargo;
- `sp1-cli` 6.10.0 (`cargo install sp1-cli --version 6.10.0 --locked`);
- the SP1 `succinct` toolchain used by the guest build (the Docker image supplies the guest rustc);
- Docker, for the SP1 guest build and the gnark Groth16 wrap step;
- SP1 Groth16 circuit artifacts for v6.1.0 (`SP1_GROTH16_CIRCUIT_PATH`);
- Foundry 1.10.0 (`forge`, `cast`, `anvil`);
- `solc` 0.8.20 for the official `sp1-contracts` v6.1.0 verifier and the repository's wrapper
  compiler settings.

The official Groth16 circuit archive is a third-party download. Its expected size is
6,211,807,514 B and its SHA-256 is
`18beebb6cd0cc9b4d4a240ee4f49511da6c2a7e51724bad4232de538a9147810`. Extract it into a staging
directory, verify the seven formal members and sizes, add `.complete`, and only then use it. Do not
install from unverified mirrors.

## 4. Build and configure

From the repository root:

```sh
export ROOT="$PWD"
export WORK="${WORK:-$(dirname "$ROOT")/fpov-work}"
export OUT="$WORK/run-output"
export ELF="$ROOT/zkvm-prover/target/elf-compilation/docker/riscv64im-succinct-zkvm-elf/release/guest"
export SP1_CONTRACTS="$WORK/sp1-contracts-v6.1.0"
export SP1_GROTH16_CIRCUIT_PATH="${SP1_GROTH16_CIRCUIT_PATH:-$WORK/.sp1/circuits/groth16}"
export SP1_CIRCUIT_MODE=release
export FOUNDRY_DIR="${FOUNDRY_DIR:-$HOME/.foundry}"
export PATH="$FOUNDRY_DIR/bin:$PATH"
export RPC="http://127.0.0.1:8545"
mkdir -p "$WORK" "$OUT"

git clone https://github.com/succinctlabs/sp1-contracts.git "$SP1_CONTRACTS"
git -C "$SP1_CONTRACTS" checkout 2ac5ecbbe473421a963d67e55f182e9a36576f7c

cargo build --release -p fp-hostlib --bins --manifest-path zkvm-prover/Cargo.toml
cargo build --release -p host-exec --manifest-path zkvm-prover/Cargo.toml
cargo build -p fp-host --manifest-path rust-verifier/Cargo.toml
```

Use a fresh shell and dedicated `CARGO_HOME`, `RUSTUP_HOME` and `TMPDIR`; do not inherit
`RUSTFLAGS`, `RUSTC_BOOTSTRAP`, `CARGO_TARGET_DIR`, `RUSTUP_TOOLCHAIN`, `SP1_DOCKER_IMAGE` or
another project's `.cargo/config.toml`. If a cargo mirror is required, record its bytes/hash; do
not let a stale global config silently change the dependency source.

Build the guest with §2.3 and verify it **before** creating a vkey record:

```sh
test "$(stat -c%s "$ELF")" = "12241992" || { echo "ELF size differs"; exit 1; }
test "$(sha256sum "$ELF" | awk '{print $1}')" = "997a0f1090e00dc68cf22d0e908bffeb17c740ef8230255a1de5e9726987cac0" \
  || { echo "ELF SHA differs; this is a new identity, not this proof"; exit 1; }
```

Create a temporary config and record without changing the committed record:

```sh
CFG="$WORK/flashprove.step9.json"
VK="$WORK/vkey.step9.json"
jq --arg elf "$ELF" --arg vk "$VK" \
  '.program.elf = $elf | .program.vkey_record = $vk | .prover.mode = "cpu"' \
  config/flashprove.json > "$CFG"

zkvm-prover/target/release/gen-vkey --root "$ROOT" --config "$CFG" --update
zkvm-prover/target/release/gen-vkey --root "$ROOT" --config "$CFG" --check-elf
zkvm-prover/target/release/gen-vkey --root "$ROOT" --config "$CFG" --check
```

`--check-elf` and `--check` must print `MATCH`; the record must show vkey
`0x00b7a890fd9e87e628a3e61afcf69513c75e084c8b685693477678d7bec59e50`. Do not point this run at
the committed `config/vkey.json` or run `--update` on it; that record is not this identity.

Check the input manifest and plan:

```sh
zkvm-prover/target/release/fp-pv manifest --root "$ROOT" \
  --config "$CFG" --check config/input-manifest.json

zkvm-prover/target/release/fp-prover prove --root "$ROOT" \
  --config "$CFG" --plan --mode cpu --proof-mode groth16
```

The manifest must print `MATCH (9 files, leaf 0, input digest 0xe0ea24c8…3294392)`. The plan must
print `PLAN ONLY`, the new ELF/vkey, `on_chain=true`, and must not create an output directory.

## 5. The accepted proof

One run, no retry and no mock:

```sh
zkvm-prover/target/release/fp-prover prove --root "$ROOT" \
  --config "$CFG" \
  --mode cpu --proof-mode groth16 \
  --out "$OUT/accepted"
```

Recorded result: `rc=0`; setup 2.3 s; internal `proof_seconds=115111.714964549`; stdout contains
`fp-prover: verified locally`; verdict `YES`, call status `0`. The output directory contains the
eight files listed in §8. `proof.bin` is the bincode-serialized `SP1ProofWithPublicValues`
(1,822 B); `proof.bytes` is the on-chain Groth16 proof (356 B); the public values are exactly
128 B; the ABI bundle is 640 B.

## 6. Local checks

```sh
FP_HOST=rust-verifier/target/debug/fp-host
ACCEPTED_ID=$(tr -d '\n' < rust-verifier/fixtures/ID.txt)
"$FP_HOST" \
  rust-verifier/fixtures/config rust-verifier/fixtures/ivk \
  rust-verifier/fixtures/example.req rust-verifier/fixtures/example.y \
  rust-verifier/fixtures/example.proof -id "$ACCEPTED_ID" -q \
  > "$OUT/accepted-fp-host.out"

zkvm-prover/target/release/fp-pv manifest --root "$ROOT" \
  --config "$CFG" --check config/input-manifest.json
zkvm-prover/target/release/fp-pv expected --root "$ROOT" \
  --config "$CFG" --fp-host-output "$OUT/accepted-fp-host.out"
zkvm-prover/target/release/fp-pv decode --file "$OUT/accepted/pv.bin"
zkvm-prover/target/release/fp-pv check --root "$ROOT" \
  --config "$CFG" --fp-host-output "$OUT/accepted-fp-host.out" \
  --pv-file "$OUT/accepted/pv.bin"
```

Recorded: manifest `MATCH`; `fp-host` exits 0 and ends with `YES`; `expected` and `decode` agree;
`check` prints `MATCH (verdict YES, id 0x79a5…22183)`. `host-exec` over the same ELF and inputs
printed `PASS`, matching the FPV1 block, and measured 27,031,247,070 total cycles.

## 7. Local on-chain verification

This was a disposable local Anvil chain, not a public deployment. The official `sp1-contracts`
v6.1.0 source was checked out at
`2ac5ecbbe473421a963d67e55f182e9a36576f7c`.

| Item | Value |
|---|---|
| `SP1VerifierGroth16.sol` source SHA-256 | `48e1db5baca3b102242ebd88280b3689a088076688146cd0d98876f5dacb76d0` |
| Complete verifier artifact JSON SHA-256 | `501cb171d70f4e98decfdca0b8e5f370727107f1f7e6c6dff91ca52df7d15ebe` |
| Deployed official runtime bytecode SHA-256 | `33234020e6c444e888bf61444ee23141f6e2c6f5ebeb4631f2caca30b49a679b` |
| `VERSION()` | `v6.1.0` |
| `VERIFIER_HASH()` | `0x4388a21c687fdd5f218d7e3d13190cac4c5355818d3605fd5fb811df468ee696` |
| `VK_ROOT()` | `0x002f850ee998974d6cc00e50cd0814b098c05bfade466d28573240d057f25352` |

The three hashes are different identities: the source hash, the artifact JSON hash, and the
deployed runtime hash. None of them is `VERIFIER_HASH()`.

Local addresses:

| Contract | Address |
|---|---|
| Official `SP1VerifierGroth16` | `0x5fbdb2315678afecb367f032d93f642f64180aa3` |
| `FlashProveZKVerifier` | `0xe7f1725e7734ce288f8367e1bb143e90bb3f0512` |
| `ExampleAgentVerifier` | `0x9fe46736679d2d9a65f0992f2272de9f3c7fa6e0` |

Deployment transactions all had receipt status `0x1`:

| Object | Transaction | Gas used |
|---|---|---:|
| Official verifier | `0x02f28cf71709fb708c5ef4633e7da4e20e824162cbe72800adefba6b9fc36452` | 2,634,905 |
| ZK wrapper | `0x475725c0ccbae56a4ec875fa5f6b5ce2c4dcb5df9b3f3115aea6581ee2da2065` | 641,090 |
| Agent wrapper | `0x81cf64b7e444e5626689d1f6d7c2afe679d2eefa3a96dd9c9014340cd303ad6c` | 906,129 |

Immutable/configuration checks: `FlashProveZKVerifier.sp1Verifier` is the official verifier and
`proofSystem` is `zk/sp1`; `ExampleAgentVerifier.verifier` is the ZK wrapper, its `metadata` is
`abi.encode(new vkey)`, `commitmentId` is `0x79a5…22183`, `acceptedVerdicts` is `6`,
`requireStatusZero` is true, and the configured agent is authorized. The official runtime bytecode
matches the artifact; wrapper runtime bytecode embeds immutables, so its artifact hash is not
expected to equal the runtime hash; the getters above are the configuration evidence.

### Matrix

Every transaction receipt status is `0x1`. The `VerificationCompleted` event came from the agent
address; topic0 is
`0x88599983653fd2e68733c0b02664ed41a66eeb7bd36a9746c8524ce98b34f40b`, and topic1/task,
topic2/agent and topic3/verificationDigest were independently checked.

| Test | Task | Transaction | Event `valid` | `usedTasks` after | Gas used |
|---|---|---|---|---:|---:|
| Valid new bundle | `0xd5af4f8c65b7d514552140b8715a98e7f54fbb6c735df57dada5f4370e1ac14b` | `0x9fb97f76fd4f8db1c0c572793cd7308c186d6bbb3234a612c27c838c0a08f305` | **true** | **true** | 312,779 |
| Repeat of valid task | `0xd5af4f8c65b7d514552140b8715a98e7f54fbb6c735df57dada5f4370e1ac14b` | `0x3954061d0bc95fcd15bb9665f430f1e12d5d04eaa0ed1ecfe62a0e125d972662` | false | true (remains) | 44,930 |
| Tampered proof (byte 355) | `0x0562e422fc96c72286118581e7fb61674766761f93f07fcf4f6d35248068e8a0` | `0xebf4c31b188fb7f419b4f937d5b7380204c7ce32cb9f77a27ac7fee600496643` | false | false | 2,827,965 |
| Tampered public values (byte 127) | `0xf4c59564abbde9779eb2a4dabd9c3a0df775c6c1394bb1bd048f373290b5da2a` | `0x9f3d35dbcbfbc881e3d608d110ea99b4b97b37caff8b6ffa9ee34c5426568fda` | false | false | 285,752 |

The valid call's calldata decoded to the exact 640-byte bundle; the public-values tamper changed
one byte at offset 127, and the proof tamper changed one byte at offset 355. The repeat is a
second transaction on the same task.

Direct calls to the deployed official verifier used `out/public_values.bin` and
`out/proof.bytes`: the valid pair returned successfully (`0x`, rc=0); the one-bit tampered proof
and one-bit tampered public values both reverted with `ProofInvalid` (custom error
`0x7fcdd1f4`). No mock verifier was used.

## 8. Artifacts and hashes

| File | Size (B) | SHA-256 |
|---|---:|---|
| `proof.bin` | 1,822 | `9938aec96bf0e671f829c186754a465a990e0486e8700ee1c0a7c64e404e25ee` |
| `proof.bytes` | 356 | `9b9f75248d1da45c3c8fc50f8ec48c00fd1467bba5b1c66147f9c27c98c874dc` |
| `public_values.bin` | 128 | `83996c635c7acb17a9b91ff96d4b67ac93b3346dddf50fc91a8a3c8eb4686e4a` |
| `public_values.hex` | 259 | `dd6965490f5cde5b695bac11b74e875cdee7c0da2c42b58d466d29aabf9f0b6f` |
| `bundle.bin` | 640 | `f12d63c4945b0bb1fabdc59fb0767554b9c035b8c1eaf577dca76773a2f50a6c` |
| `bundle.hex` | 1,283 | `b0b13c686bf09599579e43029232375a00f3b88881ed18d7f97f8ecef810dde1` |
| `pv.bin` | 128 | `83996c635c7acb17a9b91ff96d4b67ac93b3346dddf50fc91a8a3c8eb4686e4a` |
| `summary.json` | 914 | `980c38236a8984b1783476d6871c80660a1498e4fbebb87e2c24a29a37b5aa06` |

The accepted `summary.json` records `proof_seconds=115111.714964549`, `proof_mode=groth16`,
`proof_bytes=356`, `public_values_bytes=128`, `bundle_bytes=640`, `verdict=YES`, `call_status=0`,
ELF SHA-256 `997a0f10…cac0`, and vkey `0x00b7a890…9e50`.

Exact values: `proof_bin_bytes=1822`, `proof_bytes_bytes=356`, `public_values_bytes=128`, `bundle_bytes=640`, `valid_gas=312779`, `repeat_gas=44930`, `tamper_proof_gas=2827965`, `tamper_pv_gas=285752`.

## 9. Measured resources and time

| Item | Measurement |
|---|---|
| Accepted proof | 115,111.714964549 s internal; 31 h 58 min 52 s command window |
| Whole-machine used peak | 244,569,164 KiB (233.2 GiB), 5 s samples |
| Process-tree RSS peak | 236,203,636 KiB (225.3 GiB) |
| cgroup memory peak | 247,740,325,888 B (230.7 GiB) |
| Minimum disk free | 1,920,030,636 KiB (1,831.0 GiB) |
| TMPDIR / Docker root peak | 5,708 KiB / 7,081,868 KiB |
| Prover CPU peak | 6,071% |
| Samples | 22,042; no OOM, no redline, no monitor loss |

The monitor was read-only and alert-only: crossing a threshold did not kill or restart the proof.
The accepted run used no swap and no cgroup OOM event.

## 10. ELF and proof availability

The public `v1.0.0`, `v1.0.1`, and `v1.1.0` release assets predate this run. Their ELF and proof
files are **not** this run's new ELF (`997a0f10…cac0`, 12,241,992 B) or this run's proof. Do not
download an older ELF or proof and present it as this record.

No new public ELF or proof asset is claimed here, and no release URL is invented. The supported
path for this identity is: build the guest from source at commit `5d1afd74…`, verify the ELF
SHA-256 above, generate the vkey, and reproduce the proof. Publication of a new ELF/proof archive
is an owner decision and is pending; raw logs and the private evidence archive are not linked
from this repository.

## 11. Reproduction checklist

1. Check out source commit `5d1afd74a6537473b8ee252398cf15be2da7a110`.
2. Build the host tools and the Docker guest (§2.3/§4). Verify ELF size `12,241,992` and SHA-256
   `997a0f10…cac0` before creating a vkey.
3. Create a temporary config/record; run `gen-vkey --update`, `--check-elf`, and `--check`.
   Require vkey `0x00b7a890…9e50` and `MATCH`; do not overwrite the committed record.
4. Run `fp-pv manifest --check` and `fp-prover --plan --mode cpu --proof-mode groth16`; require
   `MATCH`, `PLAN ONLY`, and the new ELF/vkey.
5. Run one real CPU Groth16 proof; require `rc=0`, `verified locally`, `verdict=YES`,
   `call_status=0`, and `fp-pv check MATCH`.
6. Deploy the official v6.1.0 Groth16 verifier and wrapper stack on a local Anvil chain; send the
   valid bundle and the negative controls; require the matrix, gas, `usedTasks` and event results
   in §7.
7. Compare **identity fields** (ELF SHA-256/size, vkey, input digest, output hash, commitment,
   verdict, status). `proof.bin` bytes, proof hashes and proof time are properties of this run;
   a new proof may differ. If an identity field differs, stop: it is a different program or input.
