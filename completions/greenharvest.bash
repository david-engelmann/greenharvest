# bash completion for greenharvest
_greenharvest_completions() {
    local cur prev cmd
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    cmd="${COMP_WORDS[1]}"
    if [[ ${COMP_CWORD} -eq 1 ]]; then
        if [[ "$cur" == -* ]]; then
            COMPREPLY=( $(compgen -W "-h --help" -- "$cur") )
        else
            COMPREPLY=( $(compgen -W "ingest plan restore validate-ingest validate-report validate-quarantine validate-remaining validate-markdown validate-restore" -- "$cur") )
        fi
        return 0
    fi
    if [[ "$prev" == "--budget-ms" ]]; then
        return 0
    fi
    if [[ "$cur" == -* ]]; then
        case "$cmd" in
            plan)
                COMPREPLY=( $(compgen -W "--budget-ms --out-dir -h --help" -- "$cur") )
                ;;
            ingest|restore)
                COMPREPLY=( $(compgen -W "--out -h --help" -- "$cur") )
                ;;
            *)
                COMPREPLY=( $(compgen -W "-h --help" -- "$cur") )
                ;;
        esac
        return 0
    fi
    local IFS=$'\n'
    COMPREPLY=( $(compgen -f -- "$cur") )
}
complete -o filenames -F _greenharvest_completions greenharvest
