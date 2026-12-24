import contextlib
import io
import pathlib
import subprocess
import sys
import unittest
from unittest import mock

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2] / 'scripts'))
import hero_gif


class FrameTests(unittest.TestCase):
    def test_a_long_run_is_thinned_evenly_and_keeps_both_ends(self):
        frames = list(range(100))
        kept = hero_gif.thin(frames, 10)
        self.assertEqual((len(kept), kept[0], kept[-1]), (10, 0, 99))
        self.assertEqual(kept, sorted(set(kept)))
        self.assertEqual(hero_gif.thin([1, 2, 3], 10), [1, 2, 3])

    def test_the_last_frame_is_listed_twice_so_its_time_counts(self):
        # The concat demuxer ignores the duration of the last entry.
        listing = hero_gif.concat_list([('a.png', 1.5), ('b.png', 2)])
        self.assertEqual(listing, "file 'a.png'\nduration 1.5\nfile 'b.png'\nduration 2\nfile 'b.png'\n")


class ErrorTests(unittest.TestCase):
    def test_a_failed_conversion_is_one_error_line_and_exit_1(self):
        for failure in (subprocess.CalledProcessError(1, ['ffmpeg']),
                        hero_gif.shots.SceneError('frame 3 contains private value(s)')):
            stderr = io.StringIO()
            with mock.patch.multiple(hero_gif.shots, open_tmux=mock.DEFAULT, prepare_demo=mock.DEFAULT), \
                    mock.patch.object(hero_gif.shutil, 'which', return_value='/bin/true'), \
                    mock.patch.object(hero_gif, 'record', return_value=[('x', 1)]), \
                    mock.patch.object(hero_gif, 'encode', side_effect=failure), \
                    contextlib.redirect_stderr(stderr):
                self.assertEqual(hero_gif.main(['--binary', sys.executable]), 1)
            self.assertTrue(stderr.getvalue().startswith('error: '), stderr.getvalue())


if __name__ == '__main__':
    unittest.main()
