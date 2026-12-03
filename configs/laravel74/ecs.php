<?php

declare(strict_types=1);

use Symplify\EasyCodingStandard\Config\ECSConfig;

// PER-CS workload, run through the `--blink` Go binary.
// 24 processes to match the thread count pinned for PHPStan and Mago.
return ECSConfig::configure()
    ->withPaths([__DIR__ . '/src'])
    ->withParallel(maxNumberOfProcess: 24)
    ->withPreparedSets(perCs: true);
