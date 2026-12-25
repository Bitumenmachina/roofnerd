# The first eight hand-backs joined by the lead: one difference

Not applied. `eight-joined-lead.diff` is 461P, 461A, 461D, 452C2, 461W,
461F, 396P and 461H put on one tree by the lead, in that order, from the
tip of the branch (`git diff` of that tree against the tip, `record/`
left out). They met in four places, each joined by keeping both: 452C2's
block in `crates/world/src/vif.rs` above the comment that was there;
rows added side by side in the usage text and the verbs of
`crates/cli/src/main.rs`; the two new modules in
`crates/world/src/lib.rs`; one sentence of `docs/using.md`.

It builds here (`cargo build -p buildos -p buildos-app`, exit 0). It is
the base of the second joining run. Applied to the tip with `git apply`,
the folders hash to:

    crates  61650569e31bea1a861945e2714453a601a9942d
    demos   0c48f6c02d31507e7d13b587f68150ab6bf53289
    docs    aad7fbfd0210ab42055aaeeb91a9e2ab93e95a92
    tools   c489a8b4b996b2fc4159b7a3694bc5638dd4112a
    library b92f029bade5c7d3ded50102849377d3d62ed352
