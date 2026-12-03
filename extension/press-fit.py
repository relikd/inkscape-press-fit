__version__ = '2026-12-02'

import os
import json
import subprocess  # noqa: S404
import inkex
from inkex.transforms import Transform
from pathlib import Path
from dataclasses import asdict, dataclass
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from argparse import ArgumentParser
    from inkex.transforms import BoundingBox

BINARY_NAME = 'press-fit'


def binary_path() -> Path:
    return Path(__file__).with_name(
        'press-fit.exe' if os.name == 'nt' else 'press-fit')


@dataclass
class Settings:
    padding: float = 0.0
    unit: str = 'px'
    interval: float = 0.2
    tolerance: float = 0.05

    @staticmethod
    def path() -> Path:
        usr_dir = Path(inkex.utils.get_user_directory() or '')
        return usr_dir / 'press-fit-cfg.json'

    @staticmethod
    def load() -> 'Settings':
        try:
            return Settings(**json.loads(Settings.path().read_text('utf-8')))
        except (OSError, ValueError, TypeError):
            return Settings()

    def save(self) -> None:
        Settings.path().write_text(json.dumps(asdict(self), indent=2), 'utf-8')

    def pad(self, unit: str) -> float:
        return inkex.units.convert_unit(f'{self.padding}{self.unit}', unit)


class PressFitter(inkex.EffectExtension):
    def add_arguments(self, pars: 'ArgumentParser') -> None:
        pars.add_argument('--action', type=str)
        pars.add_argument('--padding', type=float, default=0.0)
        pars.add_argument('--unit', default='px')
        pars.add_argument('--interval', type=float, default=0.2)
        pars.add_argument('--tolerance', type=float, default=0.05)

    def effect(self) -> None:
        if self.options.action == 'settings':
            Settings(
                padding=self.options.padding,
                unit=self.options.unit,
                interval=self.options.interval,
                tolerance=self.options.tolerance,
            ).save()
            return

        if not self.svg.selection:
            inkex.utils.errormsg('No objects selected.')
            return

        cfg = Settings.load()

        try:
            gap = self.call_tool(cfg.pad('px'))
        except (subprocess.CalledProcessError, ValueError, OSError) as error:
            detail = getattr(error, 'stderr', '') or str(error)
            inkex.utils.errormsg(f'ERROR: {detail.strip()}')
            return

        if gap < 0.0:  # if -1, no other objects / obstacles found
            padding = cfg.pad(self.svg.unit)
            offset = self.dist_to_border(self.options.action, padding)
            if offset[0] or offset[1]:  # ignore (0, 0)
                self.move(offset)
        elif gap > 0.0:  # if 0, no need to move, already at the limit
            gap = inkex.units.convert_unit(f'{gap}', self.svg.unit)
            if self.options.action == 'left':
                self.move((-gap, 0))
            elif self.options.action == 'right':
                self.move((gap, 0))
            elif self.options.action == 'up':
                self.move((0, -gap))
            elif self.options.action == 'down':
                self.move((0, gap))

    def dist_to_border(self, direction: str, padding: float) \
            -> tuple[float, float]:
        left, top, w, h = self.svg.get_viewbox()
        sel: BoundingBox = self.svg.selection.bounding_box()  # type: ignore[assignment]
        if direction == 'left' and sel.left is not None:
            return (left - sel.left + padding, 0)
        if direction == 'right' and sel.right is not None:
            return (left + w - sel.right - padding, 0)
        if direction == 'up' and sel.top is not None:
            return (0, top - sel.top + padding)
        if direction == 'down' and sel.bottom is not None:
            return (0, top + h - sel.bottom - padding)
        return (0, 0)

    def call_tool(self, padding: float) -> float:
        # using `selection.id` is fine, because inkscape creates ids on the fly
        request = {
            'svg': self.svg.tostring().decode('utf8'),
            'selected_ids': list(self.svg.selection.id_dict().keys()),
            'direction': self.options.action,
            'padding': padding,
            'interval': self.options.interval,
            'tolerance': self.options.tolerance,
        }

        # Path(__file__).with_name('debug.txt').write_text(
        #     json.dumps(request, indent='  '), 'utf8')

        completed = subprocess.run(  # noqa: S603
            [binary_path()],
            input=json.dumps(request),
            text=True,
            capture_output=True,
            check=True,
        )
        return float(completed.stdout.strip())

    def move(self, delta: tuple[float, float]) -> None:
        mv = Transform(translate=delta)
        for elem in self.svg.selection:
            try:
                elem.transform = mv @ elem.transform
            except TypeError:
                elem.transform = mv * elem.transform


if __name__ == '__main__':
    PressFitter().run()
