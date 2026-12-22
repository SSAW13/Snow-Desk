#!/bin/sh
set -eu
cd "$(dirname "$0")"
gnome-extensions install --force ./dist/snow-desk@local.shell-extension.zip
if gnome-extensions info snow-desk@local >/dev/null 2>&1; then
    gnome-extensions enable snow-desk@local
    echo 'При обновлении выйдите из сеанса и войдите снова.'
else
    echo 'Выйдите из сеанса GNOME, войдите снова и выполните gnome-extensions enable snow-desk@local'
fi
