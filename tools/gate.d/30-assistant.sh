# Assistant descriptions, examples, word search and installed package resource.
step "Assistant: examples, search, rejection checks and installed wheel resource"
export PYTHONPATH="$PWD/python"
export PYTHONDONTWRITEBYTECODE=1
export RICEMATH_KNOTS_LIB="$PWD/target/release/libricemath_knots_capi.so"
python3 tools/check_assistant.py pyrmathknots --self-test
python3 tools/check_assistant.py pyrmathknots
node tests/assistant.mjs
