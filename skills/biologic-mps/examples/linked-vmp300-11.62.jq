# Alternate native layout for the two-sequence linked-cccv-peis.json example.
.metadata[0:2] = ["EC-LAB for windows v11.62 (software)", "Device : VMP-300"]
| (.techniques[] | select(.name == "Modulo Bat") | .rows) |=
  map(if .[0] == "lim1_Q" then ["lim1_Qprev_pct", "100", "100"], . else . end)
