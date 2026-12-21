# Scenery: no speckled halo above trees

- **2026-12-21: Rebuild the tree atlas mips instead of editing the atlas art.** Alternatives: alpha-to-coverage (AC shader fixed), bigger card inset. Why: plain 2x2 mips dilute alpha so the cut-off band drifts at distance; coverage-keeping, alpha-weighted mips fix it in the export only. Not yet confirmed in AC.
