# PowerShell completion for greenharvest
Register-ArgumentCompleter -Native -CommandName greenharvest -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $elements = $commandAst.CommandElements
    $subcommands = @('ingest', 'plan', 'restore', 'validate-ingest', 'validate-report', 'validate-quarantine', 'validate-remaining', 'validate-markdown', 'validate-restore')
    $subcmd = $null
    if ($elements.Count -ge 2) {
        $candidateSub = $elements[1].Extent.Text
        if ($subcommands -contains $candidateSub -and ($wordToComplete -eq '' -or $cursorPosition -gt $elements[1].Extent.EndOffset)) {
            $subcmd = $candidateSub
        }
    }
    if (-not $subcmd) {
        $top = if ($wordToComplete -like '-*') { @('-h', '--help') } else { $subcommands }
        $top | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
            [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
        }
        return
    }
    if ($wordToComplete -like '-*') {
        $opts = switch ($subcmd) {
            'plan' { @('--budget-ms', '--out-dir', '-h', '--help') }
            'ingest' { @('--out', '-h', '--help') }
            'restore' { @('--out', '-h', '--help') }
            default { @('-h', '--help') }
        }
        $opts | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
            [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_)
        }
    }
}
