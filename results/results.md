# Results

- Env: GitHub Actions `ubuntu-latest`, PHP 8.4
- PHPStan level 8; Mago `analyze` with strict toggles; ECS and PHP-CS-Fixer at PER-CS.
- All pinned to 24 threads/processes. Median of 3 runs (Rector: single run). Time in seconds.

| Project | Files (src) | Tool | Version | Cold (s) | Hot (s) |
|---------|------------:|------|---------|---------:|--------:|
| Laravel 13.45 | 1761 | PHPStan | 2.3.7 | 18.56 | 1.03 |
| Laravel 13.45 | 1761 | Mago | 1.62.0 | 1.95 |  |
| Laravel 13.45 | 1761 | ECS | 13.3.25 | 1.19 |  |
| Laravel 13.45 | 1761 | PHP-CS-Fixer | 3.95.32 | 16.69 | 15.22 |
| Laravel 13.45 | 1761 | Rector | 2.9.2 | 53.62 | 49.04 |
| Laravel 8.83 | 1084 | PHPStan | 2.3.7 | 19.53 | 0.91 |
| Laravel 8.83 | 1084 | Mago | 1.62.0 | 0.53 |  |
| Laravel 8.83 | 1084 | ECS | 13.3.25 | 0.72 |  |
| Laravel 8.83 | 1084 | PHP-CS-Fixer | 3.95.32 | 9.69 | 8.70 |
| Laravel 8.83 | 1084 | Rector | 2.9.2 | 26.16 | 24.91 |
| Laravel 5.4 | 734 | Mago | 1.62.0 | 0.32 |  |
| Laravel 5.4 | 734 | ECS | 13.3.25 | 0.52 |  |
| Laravel 5.4 | 734 | PHP-CS-Fixer | 3.95.32 | 6.30 | 5.70 |
| Laravel 5.4 | 734 | Rector | 2.9.2 | 10.45 | 9.02 |
