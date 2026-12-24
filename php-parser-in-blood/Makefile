# no tagged release yet, pinned to a commit
REPO = https://github.com/TomasVotruba/php-parser-in-blood
REV = bc0d1a2894add3597f6bae1c87e764b6a74ee852
BIN = ./php-parser-in-blood/php_parser

build:
	rm -rf php-parser-in-blood
	git clone --quiet $(REPO) php-parser-in-blood
	git -C php-parser-in-blood checkout --quiet $(REV)
	# thin LTO + PGO, the release build of the project
	php-parser-in-blood/tools/build-release.sh php-parser-in-blood/php_parser

run:
	time $(BIN) bench ../laravel

dump:
	$(BIN) ../sample-class.php
