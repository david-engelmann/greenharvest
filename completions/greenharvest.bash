# bash completion for greenharvest
_greenharvest_completions() {
    local cur prev
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    if [[ "$cur" == -* ]] || [[ ${COMP_CWORD} -eq 1 ]]; then
        COMPREPLY=( $(compgen -W "ingest plan restore validate-ingest validate-report validate-quarantine validate-remaining validate-markdown validate-restore --out --budget-ms --out-dir -h --help" -- "$cur") )
        return 0
    fi
    COMPREPLY=( $(compgen -f -- "$cur") )
}
complete -F _greenharvest_completions greenharvest
