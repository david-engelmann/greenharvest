# Examples

The files in this folder are the artifacts of one plan under a 600 millisecond budget over `examples/records.json`. Re-run the commands below to refresh them.

```
greenharvest plan examples/records.json --budget-ms 600 --out-dir /tmp/gh-plan
cat /tmp/gh-plan/report.md
greenharvest restore /tmp/gh-plan/remaining.json /tmp/gh-plan/quarantine.json --out /tmp/gh-plan/restored.json
greenharvest validate-restore /tmp/gh-plan/remaining.json /tmp/gh-plan/quarantine.json /tmp/gh-plan/restored.json
diff examples/records.json /tmp/gh-plan/restored.json
```

The final `diff` prints nothing, because the restored record set is byte-identical to the input. `validate-restore` exits at 0. The committed copies are `examples/report.md`, `examples/report.json`, `examples/remaining.json`, and `examples/quarantine.json`. In this run the survivors stand at 465 milliseconds of runtime, and `test_eta` and `test_epsilon` are proposed for quarantine.
