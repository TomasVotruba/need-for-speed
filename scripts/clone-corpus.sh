#!/usr/bin/env bash
# Clone one parser-benchmark corpus into ./corpus: symfony | magento | moodle
set -euo pipefail

case "${1:-}" in
    symfony)
        git clone --depth 1 https://github.com/symfony/symfony corpus
        composer install --no-interaction --no-progress --no-scripts --no-plugins --ignore-platform-reqs --working-dir=corpus
        ;;
    magento)
        git clone --depth 1 https://github.com/magento/magento2 corpus
        composer install --no-interaction --no-progress --no-scripts --no-plugins --no-dev --ignore-platform-reqs --working-dir=corpus
        ;;
    moodle)
        # third-party libraries are bundled in the repo, no Composer needed
        git clone --depth 1 https://github.com/moodle/moodle corpus
        ;;
    *)
        echo "usage: $0 symfony|magento|moodle" >&2
        exit 1
        ;;
esac

# drop test dirs - they hold intentionally-broken PHP fixtures that crash some parsers
find corpus -depth -type d \( -name tests -o -name Tests -o -name Test -o -name fixtures -o -name Fixtures \) -exec rm -rf {} +

echo "corpus: $(find corpus -name '*.php' -type f | wc -l) PHP files"
