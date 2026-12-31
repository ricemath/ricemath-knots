#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
JS_TOOLS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}
PATH="$JS_TOOLS/node_modules/.bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin"
export PATH LC_ALL=C.UTF-8
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-fixed
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: include new files before their first commit
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

lint_capi() {
    C_INC="-I capi/include"
    C_FILES=$(files capi '*.c')
    W="-Wall -Wextra -Wpedantic -Werror"
    for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
    for h in $(files capi 'include/*.h'); do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
}

# Each TypeScript project below the folder.
type_check() {
    for p in $(files "$1" 'tsconfig*.json' '*/tsconfig*.json'); do tsc --noEmit -p "$p" || return 1; done
}

lint_wasm() {
    for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || return 1; done
    if [ -f tools/lint/tsconfig.lint.json ]; then tsc -p tools/lint/tsconfig.lint.json; else type_check wasm; fi
}

lint_go() {
    # Lint caches stay writable when the caller's home is mounted read-only.
    export XDG_CACHE_HOME="${XDG_CACHE_HOME:-$PWD/target/lint-cache}"
    export GOLANGCI_LINT_CACHE="${GOLANGCI_LINT_CACHE:-$XDG_CACHE_HOME/golangci-lint}"
    mkdir -p "$GOLANGCI_LINT_CACHE"
    for tool in gofumpt goimports; do
        out=$("$tool" -l go) || return 1
        if [ -n "$out" ]; then printf '%s\n' "$out"; return 1; fi
    done
    (cd go && go vet ./... && staticcheck ./... && golangci-lint run --allow-serial-runners ./...)
}

lint_ada() {
    export ADA_BUILD_ROOT="$PWD/target/ada"
    export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
    mkdir -p "$ADA_BUILD_ROOT"
    gnatformat --check --no-project ada/src/*.ad? ada/tests/*.adb || return 1
    gnatcheck -P ada/ricemath_knots.gpr -U -o "$OUT/gnatcheck.out" -rules -from="$PWD/ada/gnatcheck.rules"
}

lint_r() {
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    javac -Xlint:all -Werror --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/knots/*.java || return 1
    javac -Xlint:all -Werror --release 22 -cp "$OUT/java" -d "$OUT/java-test" java/src/test/java/com/ricemath/knots/*.java || return 1
    javac -Xlint:all -Werror --release 22 -cp "$OUT/java" -d "$OUT/java-example" java/examples/Example.java || return 1
    javadoc -Xdoclint:all -Werror -quiet --release 22 -d "$OUT/java-doc" java/src/main/java/com/ricemath/knots/*.java
}

lint_csharp() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_fortran() { # a file waits until the modules that it uses exist
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostics" || wait="$wait $f"
        done
        [ "$wait" != " $todo" ] && [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/diagnostics" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall -Werror $COBOL_FORM $books "$f" || return 1
    done
}

lint_perl() {
    PERL_FILES=$(files perl '*.pm' '*.t' '*.pl' 'Makefile.PL')
    for f in $PERL_FILES; do
        perl -Iperl/lib -c "$f" || return 1
        perlcritic --profile perl/.perlcriticrc --severity 3 "$f" || return 1
        perltidy --profile=perl/.perltidyrc -st "$f" > "$OUT/tidy" || return 1
        diff -u "$f" "$OUT/tidy" || return 1
    done
    for f in $(files perl 'lib/*.pm'); do
        pod_output=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$pod_output"; return 1; }
        printf '%s\n' "$pod_output"
        if printf '%s\n' "$pod_output" | grep -q '\*\*\* WARNING:'; then return 1; fi
    done
}

lint_matlab() {
    for T in mh_style mh_lint "mh_metric --ci"; do $T matlab || return 1; done
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $(mkoctfile -p OCTINCLUDEDIR)"
# shellcheck disable=SC2086
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c
}

lint_excel() {
    tsc -p excel/tsconfig.json --noEmit || return 1
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts || return 1
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests || return 1
    prettier --config excel/package.json --check excel
}

lint_excel_xll() {
    XLL_CC=${XLL_CC:-x86_64-w64-mingw32-gcc}
    XLL_INCLUDE="$(dirname "$("$XLL_CC" -print-file-name=libkernel32.a)")/../include"
  clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
  cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c
}

lint_kotlin() {
    javac --release 22 -d "$OUT/kotlin-java" java/src/main/java/com/ricemath/knots/*.java || return 1
    kotlinc -Werror -jvm-target 22 -cp "$OUT/kotlin-java" -d "$OUT/kotlin" $(files kotlin '*.kt')
}

lint_php() {
    for f in $(files php '*.php'); do php -l "$f" >/dev/null || return 1; done
}

lint_swift() {
    for f in $(files swift '*.swift'); do swiftc -frontend -parse "$f" || return 1; done
}

lint_vb() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    # Use errexit inside each language so an early finding cannot be hidden by a later success.
    (set -e; case "$language" in excel-xll) lint_excel_xll ;; *) lint_"$language" ;; esac) >"$OUT/$language.txt" 2>&1
    status=$?
    if [ "$status" -ne 0 ]; then
        cat "$OUT/$language.txt"
        echo "lint: $language has findings"
        touch "$OUT/red"
    fi
    echo "lint: $language is done"
done
test ! -e "$OUT/red"
