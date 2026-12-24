import pathlib
import sys
import unittest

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


if __name__ == '__main__':
    unittest.main()
