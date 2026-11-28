# PowerShell completion for greenharvest
Register-ArgumentCompleter -Native -CommandName greenharvest -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $candidates = @('ingest', 'plan', 'restore', 'validate-ingest', 'validate-report', 'validate-quarantine', 'validate-remaining', 'validate-markdown', 'validate-restore', '--out', '--budget-ms', '--out-dir', '-h', '--help')
    $candidates | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
    }
}
