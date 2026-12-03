#!/bin/sh
ADDON_NAME=relikd-press-fit

cd "$(dirname "$0")" || exit 1

OS=$(uname -s)

##############################################
# detect inkscape user paths & helper methods
##############################################

detect_inkscape_binary() {
	if [ "$OS" = Darwin ]; then
		bundle=$(mdfind "kMDItemCFBundleIdentifier == 'org.inkscape.Inkscape'" | head -n 1)
		INKSCAPE_BINARY="$bundle/Contents/MacOS/inkscape"
	elif [ "$OS" = Linux ]; then
		INKSCAPE_BINARY=$(command -v inkscape 2>/dev/null || true)
	else
		echo 'Unsupported operating system. Follow manual installation steps.' >&2
		exit 1
	fi
	[ -x "$INKSCAPE_BINARY" ]
}

detect_user_data_dir() {
	USER_DATA=$("$INKSCAPE_BINARY" --user-data-directory 2>/dev/null | tail -n 1)

	if [ "$OS" = Linux ] && [ ! -d "$USER_DATA" ]; then
		if [ -d "$HOME/.config/inkscape" ]; then
			USER_DATA="$HOME/.config/inkscape"
		elif [ -d "$HOME/.inkscape" ]; then
			USER_DATA="$HOME/.inkscape"
		fi
	fi
	[ -d "$USER_DATA" ]
}

detect_system_data_dir() {
	SYSTEM_DATA=$("$INKSCAPE_BINARY" --system-data-directory 2>/dev/null | tail -n 1)

	if [ "$OS" = Linux ] && [ ! -d "$SYSTEM_DATA" ]; then
		if [ -d /usr/share/inkscape ]; then
			SYSTEM_DATA=/usr/share/inkscape
		elif [ -d /usr/local/share/inkscape ]; then
			SYSTEM_DATA=/usr/local/share/inkscape
		fi
	fi
	[ -d "$SYSTEM_DATA" ]
}

ask_overwrite() {
	printf 'Addon already exists. Overwrite? [Y/n] '
	read -r ans
	case "$ans" in
		[nN]*) echo 'Abort'; exit 0;;
		*) ;;
	esac
}

ask_install_method() {
	echo 'How do you want to install this addon?'
	echo ' [c]opy:    Assets are copied (standalone install).'
	echo '            (this install dir can be deleted afterwards)'
	echo ' [s]ymlink: Assets are linked and automatically updated.'
	echo '            Usually "git pull" is enough to update the addon.'
	echo '            (this install dir must stay at exactly this place)'
	echo
	echo 'In either case, you can re-run this install script to change it later on.'
	if [ -L "$USER_DATA/extensions/$ADDON_NAME" ]; then
		fallback=symlink
	else
		fallback=copy
	fi
	printf "(default: %s): " $fallback
	read -r ans
	case "${ans:-$fallback}" in
	  [sS]*) METHOD='symlink';;
	  *) METHOD='copy';;
	esac
}

install_extension() {
	mkdir -p "$USER_DATA/extensions"
	rm -rf "$USER_DATA/extensions/$ADDON_NAME"
	if [ $METHOD = 'symlink' ]; then
		ln -s "$PWD/extension" "$USER_DATA/extensions/$ADDON_NAME"
	else
		cp -R extension "$USER_DATA/extensions/$ADDON_NAME"
	fi
}

install_icons() {
	mkdir -p "$USER_DATA/icons"
	for x in icons/*.svg; do
		rm -rf "${USER_DATA:-}/$x"
		if [ $METHOD = 'symlink' ]; then
			ln -s "$PWD/$x" "$USER_DATA/$x"
		else
			cp "$x" "$USER_DATA/$x"
		fi
	done
}

copy_system_ui() {
	if [ ! -e "$USER_DATA/ui/$1" ]; then
		if [ ! -d "$SYSTEM_DATA" ]; then
			if ! detect_system_data_dir; then
				echo "ERROR: Could not find inkscape toolbar '$1'" >&2
				exit 1
			fi
		fi

		mkdir -p "$USER_DATA/ui"
		cp "$SYSTEM_DATA/ui/$1" "$USER_DATA/ui/$1" || exit 1
	fi
}

install_ui() {
	python3 - "$USER_DATA/ui/$1" "ui/$1" <<'PY'
import re
import sys
from pathlib import Path

snippet = Path(sys.argv[2]).read_text()
target = Path(sys.argv[1])
target_text = target.read_text()

pattern = r"""<property\s+name=["']action-name["']\s*>(.*?)</property>"""
snippet_ids = {value.strip() for value in re.findall(pattern, snippet, re.S)}
target_ids = {value.strip() for value in re.findall(pattern, target_text, re.S)}

if not snippet_ids.intersection(target_ids):
    before, after = target_text.rsplit("</object>", 1)
    target.write_text(before + snippet.rstrip() + "\n  </object>" + after)
    print(f'ui/{target.name}: new buttons added.')
else:
    print(f'ui/{target.name}: up-to-date.')
PY
}


######################
# compile rust binary
######################

auto_recompile() {
	binary_name=$(grep name Cargo.toml | head -n 1 | cut -d'"' -f2)
	# if windows, append .exe
	toml_ver=$(grep version Cargo.toml | head -n 1 | cut -d'"' -f2)
	BINARY_SRC_PATH="target/release/$binary_name"
	if [ $METHOD = 'symlink' ]; then
		BINARY_DST_PATH=extension/$binary_name
	else
		BINARY_DST_PATH=$USER_DATA/extensions/$ADDON_NAME/$binary_name
	fi
	if [ -x "$BINARY_DST_PATH" ]; then
		installed_ver=$(echo | "$BINARY_DST_PATH" --version 2>/dev/null)
	else
		installed_ver=0
	fi
	# check if both versions match
	if [ "$installed_ver" != "$toml_ver" ]; then
		echo 'Rust-binary: re-compiling ...'
		cargo build --release || exit 1
		return
	elif [ $METHOD = 'copy' ]; then
		mkdir -p target/release
		cp "$BINARY_DST_PATH" "$BINARY_SRC_PATH"
	else
		BINARY_SRC_PATH=''
	fi
	echo 'Rust-binary: up-to-date'
}

install_binary() {
	if [ -e "$BINARY_SRC_PATH" ]; then
		cp "$BINARY_SRC_PATH" "$BINARY_DST_PATH"
		rm -rf target
	fi
}


###################
# main entry point
###################

if ! detect_inkscape_binary; then
	echo 'Inkscape binary not found. Follow manual installation steps.' >&2
	exit 1
fi

if ! detect_user_data_dir; then
	echo "Inkscape data directory not found. Follow manual installation steps." >&2
	exit 1
fi

if [ -e "$USER_DATA/extensions/$ADDON_NAME" ]; then
	ask_overwrite
fi

ask_install_method
echo "using: $METHOD"

auto_recompile
install_extension
install_binary

if [ -d icons ]; then
	install_icons
fi

for file in ui/*.ui; do
	[ -f "$file" ] || continue
	copy_system_ui "$(basename "$file")"
	install_ui "$(basename "$file")"
done
