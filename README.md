<p align="center">
  <img src="assets/header.png" alt="rattle-svm by ZODs Labs: Solana programs you can prove. A compiler from Rattle, Anthropic's verified Rust-like language, to Solana bytecode." width="100%">
</p>

# Solana programs you can prove

<p>
  <img alt="Status: building the Solana model" src="https://img.shields.io/badge/status-building_the_Solana_model-34d399?style=flat-square&labelColor=060d14">
  <img alt="Source language: Rattle" src="https://img.shields.io/badge/language-Rattle-42c8ff?style=flat-square&labelColor=060d14">
  <img alt="Target: Solana sBPF v3" src="https://img.shields.io/badge/target-Solana_sBPF_v3-42c8ff?style=flat-square&labelColor=060d14">
  <a href="https://www.zods.pro"><img alt="By ZODs Labs" src="https://img.shields.io/badge/by-ZODs_Labs-42c8ff?style=flat-square&labelColor=060d14"></a>
</p>

**rattle-svm** will compile [Rattle](https://github.com/anthropics/rattle), Anthropic's verified
Rust-like language, to Solana programs. You write the program and state what it must never do. The
build passes only when that is proved.

> [!IMPORTANT]
> **There is nothing to install yet.** There is no compiler. The project is building its model of
> Solana in Rattle's proof language, and testing that model against what real validators do.
> [Where it stands](#where-it-stands) says what exists today, and the [roadmap](#roadmap) what comes
> next. Star or watch the repository to follow along.

## Why

A Solana program holds other people's money, and the usual ways to trust one have gaps.

| Today | What it tells you | What it can't tell you |
|---|---|---|
| Tests | It worked for the cases someone thought of | What happens for every other input |
| An audit | Experts read it and reported what they found | That nothing was missed |
| A verified build | The deployed program matches this source | That the source is correct |
| **A proof** | **The stated rule holds for every input** | **Anything the rule doesn't mention** |

The last row is the one this project is about. A proof doesn't replace an audit. It settles the
questions you can state exactly, so people can spend their time on the rest.

## How it works

```mermaid
flowchart LR
    A["program.rt<br/>code and contract"] --> B["MIR<br/>Rattle's compiler form"]
    B --> C["rattle-svm"]
    C --> D["program.so<br/>Solana sBPF"]
    B -. "proof checked by AnTT" .-> E["Verdict"]

    classDef step fill:#060d14,stroke:#42c8ff,color:#f2f6f9
    classDef ok fill:#060d14,stroke:#34d399,color:#f2f6f9
    class A,B,C,D step
    class E ok
```

1. **You write Rattle.** It looks and feels like Rust, with ownership, borrowing, enums and traits.
2. **You state a contract.** It says what must hold when the program runs, for any accounts and any
   instruction data.
3. **The proof is checked.** AnTT, Rattle's proof checker, accepts it or the build fails.
4. **rattle-svm writes the program.** It turns the same form that was proved into Solana bytecode.

### The idea that makes it different

Rattle already treats the operating system as a plug-in: a target, a table of system calls, and a way to
load the input. Linux is the only one it ships with. **We are adding Solana as the second.**

So Solana isn't a library on top of the language. Accounts are the program's input, calls to other
programs are its system calls, and a contract on `main` covers every transaction that reaches it.

## What it will look like

A sketch of the design, not working code. The syntax will change.

```rust
fn main() -> u8
    // At every moment, the only outside calls are these two transfers.
    always io { specs.OnlyTransfers [ user_to_vault, vault_to_user ] io.log }
    // If it succeeds, the pool's reserves still satisfy x * y >= k.
    ensures io { result ≡ 0 → specs.KeepsItsProduct io.new }
{
    let (mut pool, order) = svm::input::<Pool, Swap>();
    let amount_out = pool.quote(order.amount_in);
    pool.swap(order, amount_out)
}
```

## What you will be able to prove

| Guarantee | In plain words |
|---|---|
| Bounded calls | The program can only ever make the outside calls it lists |
| Solvency | The pool can always cover what it owes |
| No hidden controls | There is no way to pause, mint or change a fee |
| Fair launch | Everyone in the same batch pays the same price |
| Locked creator | The creator can't sell faster than the published schedule |

Some mistakes shouldn't need a proof at all. Using an account after another program may have changed it,
without reading it again, is meant to be a compile error.

**What a proof can't do:** stop a price from falling, stop one person from using many wallets, or protect
you from a program whose owner can still replace its code. Nor does it promise that a program never fails
on Solana: a run can still use up its compute budget, and a write to account data the program doesn't own
fails there, which the account library is meant never to make.

## Where it stands

Milestone 0 set up the repository: its rules, its checks, and a simulator to run programs in. Milestone 1
is under way. It states Solana as a Rattle platform and tests that statement against real validators.
*Tested* below means checked on concrete cases. *Proved* means a machine-checked proof against our model
of Solana, not yet against the deployed bytes.

| Part | Today | How far it is shown |
|---|---|---|
| Solana's target: 64-bit, little-endian, no threads, 128-bit integers aligned to 8 | Written in AnTT, each value with its source in Agave, sBPF or Solana's Rust | Tested |
| The loader: which inputs a validator may give a program, and how Agave lays them out | Checked against all 1,000 serialization cases of [Firedancer's conformance suite](https://github.com/firedancer-io/test-vectors), at a pinned commit. Every input is allowed, and every buffer hash, memory region, field address and account's data matches | Tested |
| Where each part of the input lies in memory | Rattle accepts the placement that Agave uses for every input the loader allows, and every such input loads wherever its parts are placed | Proved |
| The system calls: log, invoke, return data, finish, exit and report | Each is a row of Rattle's table of system calls, with its source. Each signature a program declares fits its row | Proved that the signatures fit. The rows are not yet tested against validators |
| Solana's system calls inside Rattle | Three small numbered patches, applied to a pinned copy of Rattle and checked by hash | Tested |
| Solana as a whole platform | Two tiny programs, one that exits and one that reads its input, carry Rattle's own guarantee on Solana's target, limits, system calls and loader | Proved, against our model. The step from the model's loader to Agave's real run is not yet proved |
| The compiler, the account library and example programs | Not started. A first proved program, a counter, is in progress | Not yet |

Every statement here has its evidence listed in [docs/assurance/CLAIMS.md](docs/assurance/CLAIMS.md).

## Roadmap

- [x] Study Rattle and the existing work on Solana
- [x] Design the platform model and how it is checked
- [ ] Solana as a Rattle platform: accounts, system calls, results. In progress: the target, the loader
      and the system calls are written, and the loader matches all 1,000 recorded serialization cases
- [ ] First programs running in a local simulator
- [ ] Account library, 128-bit math and token transfers
- [ ] A token pool with its rules proved
- [ ] Optimized output, with compute units measured against Rust
- [ ] Proof carried down to the deployed bytes
- [ ] A fair launch on devnet, with its guarantees published

## Start here

Until there is a compiler to run, these are the best places to learn the ideas:

| Read | For |
|---|---|
| [Rattle's guide](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md) | The language, contracts and proofs |
| [AnTT's primer](https://github.com/anthropics/rattle/blob/main/antt/docs/primer.md) | The language that contracts are written in |
| [Rattle's threat model](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md) | What a Rattle proof does and doesn't promise |
| [Solana's program docs](https://solana.com/docs/core/programs) | Accounts, instructions and calls between programs |
| [Our architecture](docs/ARCHITECTURE.md) and [decisions](docs/adr/) | How rattle-svm is built, and why |
| [Our standard](docs/STANDARD.md) and [claims](docs/assurance/CLAIMS.md) | How every claim here is tiered and backed by evidence |

Ideas and questions are welcome in [issues](https://github.com/ZODs-Labs/rattle-svm/issues).

## FAQ

**Can I use it for real money?**
No. Rattle itself is an unaudited research preview that says not to use it in production, and
rattle-svm will inherit that. Nothing built with it should hold real funds before an independent audit.

**How is this different from lean-svm?**
[lean-svm](https://github.com/aeyakovenko/lean-svm) compiles Lean 4 to Solana and works today. We learned
a lot from it. rattle-svm starts from a Rust-like language instead, and makes Solana part of that
language's own proofs.

**Do I have to write proofs by hand?**
For some rules, yes. Rattle proves much of the routine memory safety for you and leaves a list of goals.
It was also designed with AI models helping to write proofs, and the checker doesn't care who wrote them.

## Credits

Built by [ZODs Labs](https://www.zods.pro) on the work of others: Anthropic's
[Rattle](https://github.com/anthropics/rattle), Anatoly Yakovenko's
[lean-svm](https://github.com/aeyakovenko/lean-svm), the Solana developers behind
[sBPF](https://github.com/anza-xyz/sbpf), and the Firedancer team's
[conformance test vectors](https://github.com/firedancer-io/test-vectors).

This is an independent project. It is not affiliated with or endorsed by Anthropic or the Solana
Foundation.

<p align="center">
  <a href="https://www.zods.pro">zods.pro</a> · <a href="https://x.com/zodsonsol">@zodsonsol</a>
</p>
