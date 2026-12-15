# PHP with the intl extension (NumberFormatter), which composer:2 lacks.
FROM php:8.3-cli

RUN apt-get update \
    && apt-get install --no-install-recommends --yes git unzip libicu-dev \
    && docker-php-ext-install intl \
    && rm -rf /var/lib/apt/lists/*

COPY --from=composer:2 /usr/bin/composer /usr/bin/composer
