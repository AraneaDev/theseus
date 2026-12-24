import unittest

import pane

FRAME = [
    ' theseus   report        stage 1 of 2 ',
    '┌──────────┬─────────────────────────┐',
    '│ STAGES 2 │  Stages 1 │ Files 0     │',
    '│ ✓ > one  │ > row │ with a bar      │',
    '│          ├─────────────────────────┤',
    '│          │ DETAIL  record 1 of 9   │',
    '│          │ first │ line            │',
    '│          │ second                  │',
    '└──────────┴─────────────────────────┘',
    ' Tab/Enter focus                      ',
]


class PaneTests(unittest.TestCase):
    def test_body_is_only_what_is_inside_the_pane(self):
        self.assertEqual([row.strip() for row in pane.body(FRAME, 'DETAIL  record 1 of')],
                         ['first │ line', 'second'])
        self.assertIsNone(pane.body(FRAME, 'DETAIL  record 2 of'))

    def test_pane_without_its_lower_edge_is_not_a_pane(self):
        self.assertIsNone(pane.body(FRAME[:-2], 'DETAIL  record'))

    def test_frame_is_complete_only_at_the_actual_width(self):
        width = len(FRAME[0])
        self.assertTrue(pane.complete(FRAME, width))
        self.assertFalse(pane.complete(FRAME, width + 10))
        self.assertFalse(pane.complete(FRAME[:-2] + FRAME[-1:], width))


if __name__ == '__main__':
    unittest.main()
