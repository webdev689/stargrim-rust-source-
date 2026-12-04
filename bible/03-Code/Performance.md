---
type: reference
code:
  - Cargo.toml
  - .github/workflows/ci.yml
  - tools/claude-toolkit/cargo-lock.sh
  - crates/game/src/lib.rs#PERF
  - crates/game/src/lib.rs#LONGEST_FRAME
  - tools/prototype/export.py#main
---
# Performance

What keeps the game, its builds and its checks fast, carried over from what No Shores learned. Nothing is tuned
without a number first: the game's own readout below, or a timed run ([[Testing]], "Measuring").

## In place

- **Builds** (`Cargo.toml`): a debug build optimises the game's own code a little and every dependency fully, with
  line tables only for debugging, so Bevy runs at a usable frame rate while the game's code rebuilds quickly. A
  release build links with thin LTO and one codegen unit. Rust links with LLD on Linux already; mold was no faster.
- **One build at a time** in a Claude session: the kit's `cargo` waits while another build runs on the machine
  (`cargo-lock.sh`, [[Toolkit]]), since builds side by side across worktrees filled the disk and starved the CPU.
- **CI in two parts**, side by side ([[Checks]]): the lints check Bevy and the tests compile it, so one runner would
  build it twice in a row. The tests run through cargo-nextest, every crate's at once, each in a process of its own.
  Only `main` saves its build to the cache, so pull requests' builds of Bevy do not push it out.
- **The frame readout**: `STARGRIM_PERF=1 cargo run -p game` logs the frame time and frames a second each second, and
  each render pass's time on the GPU where the driver offers timestamps (Vulkan and DX12).
- **A frame counts for at most 0.1 s**, so a stall does not carry the player across the deck in one step.
- **The forge's export** makes its schemes side by side, and skips a scheme whose models were made from the same
  code ([[Forge]]).

## When it comes

Each of these comes over once the game has what it needs; until then it is not built
([[The Game's Scope Is Undecided]]).

| Once | What comes |
|---|---|
| The tests take ten minutes to build in CI | They build once into a nextest archive, shared over two runners, as No Shores' xtask and CI do |
| There are more colour schemes or figures | One mesh for each figure, its colours set in the game, rather than a copy of the meshes for each scheme |
| There are levels | Budgets as tests: a headless app counts the meshes and triangles each view draws, never milliseconds, as CI has no GPU |
| The forge makes props and levels | Triangle budgets in the export. The glTF stays uncompressed: Bevy reads none of Draco, mesh quantisation or meshopt |
| There are outdoor levels | Levels of detail with a dithered crossfade (`VisibilityRange`) |
| There are skeletons | Culling bounds that cover all a skin moves; far figures posed less often (each frame within 10 m, every second to 25 m, every third beyond) |
| Levels cast shadows | A near shadow map redrawn each frame, a far one kept until the eye or the sun moves; small props cast none |
| The frame time bites | A render scale, stepped down when the GPU takes over 90% of the frame, back up after 10 s under 70% |
| Levels are generated | Heavy work spread over frames on Bevy's task pools: 2 ms a frame in play, 30 ms behind a loading screen |
| There is a loading screen | Each material and mesh drawn once behind it until no pipeline is left compiling, so nothing pops in |
| There are several areas | The next one loaded ahead; files named by their content; caps on what stays in memory |
| Co-op is built | The game's rules tick 60 times a second, and not at all with no player; the state is sent as changes from a base |
| There is a HUD | One instanced draw from one atlas |
| There are shaders of our own | Validated by naga in the checks |
| Systems run hot each frame | Nothing allocated per frame: a `Local<Vec<_>>` reused, mesh and material handles shared so Bevy batches them |

Left out: No Shores' work for the browser and phones (WebGPU in a worker, browser storage, a battery saver), and
sccache, which No Shores offered but did not adopt.
