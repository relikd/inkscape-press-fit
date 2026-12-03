#!/bin/sh
ADDON_NAME=press-fit

# set -eu

cd "$(dirname "$0")" || exit 1

############################
# detect inkscape user path
############################

os=$(uname -s)

if [ "$os" = Darwin ]; then
	bundle=$(mdfind "kMDItemCFBundleIdentifier == 'org.inkscape.Inkscape'" | head -n 1)
	inkscape="$bundle/Contents/MacOS/inkscape"
elif [ "$os" = Linux ]; then
	inkscape=$(command -v inkscape 2>/dev/null || true)
else
	echo 'Unsupported operating system. Follow manual installation steps.' >&2
	exit 1
fi

if [ ! -x "$inkscape" ]; then
	echo 'Inkscape binary not found. Follow manual installation steps.' >&2
	exit 1
fi

user_data=$("$inkscape" --user-data-directory 2>/dev/null | tail -n 1)

if [ "$os" = Linux ] && [ ! -d "$user_data" ]; then
	if [ -d "$HOME/.config/inkscape" ]; then
		user_data="$HOME/.config/inkscape"
	elif [ -d "$HOME/.inkscape" ]; then
		user_data="$HOME/.inkscape"
	fi
fi

if [ ! -d "$user_data" ] ; then
	echo "Inkscape data directory not found. Follow manual installation steps." >&2
	exit 1
fi

########################
# actual install
########################

user_extension=$user_data/extensions/$ADDON_NAME

if [ -e "$user_extension" ]; then
	printf 'Addon already exists. Overwrite? [Y/n] '
	read -r answer
	case "$answer" in
		[nN]*) echo "Abort"; exit 0 ;;
		*) ;;
	esac
fi

printf 'Install extension by [C]opy or [s]ymlink? '
read -r method
case "$method" in
  [sS]*) symlink=true;;
  *) symlink=false;;
esac

mkdir -p "$user_data/extensions" "$user_data/icons"

rm -rf "${user_data:-}/extensions/$ADDON_NAME"
if $symlink; then
	ln -s "$PWD/extension" "$user_extension"
else
	cp -R extension "$user_extension"
fi

for x in icons/*.svg; do
	rm -rf "${user_data:-}/$x"
	if $symlink; then
		ln -s "$PWD/$x" "$user_data/$x"
	else
		cp "$x" "$user_data/$x"
	fi
done


###########################
# install commands toolbar
###########################

user_toolbar=$user_data/ui/toolbar-commands.ui

if [ ! -e "$user_toolbar" ]; then
	system_data=$("$inkscape" --system-data-directory 2>/dev/null | tail -n 1)

	if [ "$os" = Linux ] && [ ! -d "$system_data" ]; then
		if [ -d /usr/share/inkscape ]; then
			system_data=/usr/share/inkscape
		elif [ -d /usr/local/share/inkscape ]; then
			system_data=/usr/local/share/inkscape
		fi
	fi

	if [ -d "$system_data" ]; then
		mkdir -p "$user_data/ui"
		cp "$system_data/ui/toolbar-commands.ui" "$user_toolbar" || exit 1
	else
		echo 'ERROR: Could not copy inkscape "toolbar-commands.ui"' >&2
		exit 1
	fi
fi

python3 - "$user_toolbar" <<'PY'
import re
import sys
from pathlib import Path

snippet = Path("toolbar-buttons.xml").read_text()
target = Path(sys.argv[1])
target_text = target.read_text()

pattern = r"""<property\s+name=["']action-name["']\s*>(.*?)</property>"""
snippet_ids = {value.strip() for value in re.findall(pattern, snippet, re.S)}
target_ids = {value.strip() for value in re.findall(pattern, target_text, re.S)}

if not snippet_ids.intersection(target_ids):
    before, after = target_text.rsplit("</object>", 1)
    target.write_text(before + snippet.rstrip() + "\n  </object>" + after)
    print('Toolbar: new buttons added.')
else:
    print('Toolbar: already up-to-date.')
PY
