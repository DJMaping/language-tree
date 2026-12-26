# Names for the Victoria 3 mod

People's names and town names for the 42 Ayuma cultures, made from the chart
language each speaks in 1586 AFA (`ayuma-cultures.json`). Remake with
`npm run victoria` (about 20 minutes).

| File in `out/` | What it is |
|---|---|
| `culture_names.csv` | The columns of the mod's `tools/data/culture_names.csv`, plus `female_first_names`. |
| `andah_names_l_english.yml` | The spelling of every name. Goes in the mod's `localization/english/`. |
| `name_meanings.csv` | What each person's name means. |
| `town_names.csv` | Up to 60 town names per culture with meanings. Not wired into the game: its hubs keep their own names. |

## Putting it in the mod

1. `npm run victoria -- --mod "<mod folder>"` writes `out/culture_names.merged.csv`:
   the mod's own list with the placeholder rows replaced. Rows marked `canon`
   (the 1704 World Cup squads) stay as they are. Copy it over
   `tools/data/culture_names.csv`, copy the `.yml` across, and rebuild the mod.
2. The mod's `tools/emit_mod_files.py` gives women the men's names. To use the
   women's names, read the `female_first_names` column next to `first_names`
   where it loads the name pools, and use it for the two `female_..._first_names`
   lines. It takes the first 24 names of each list.

The mod itself is only read. The merged file holds the mod's own rows, so it is
not kept in git.
