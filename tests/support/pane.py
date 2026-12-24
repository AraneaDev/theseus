"""Read the panes that the workbench draws as one line grid.

Harnesses pin COLORTERM to an empty value: with truecolor the workbench fills
its panels instead, and there would be no lines to go by.
"""

SIDES = '│┃'


def body(lines, heading):
    """Rows inside the pane with this heading; None unless its lower edge shows too."""
    for row, line in enumerate(lines):
        at = line.find(heading)
        if at < 0:
            continue
        left = max(line.rfind(side, 0, at) for side in SIDES)
        right = min((x for x in (line.find(side, at) for side in SIDES) if x >= 0), default=-1)
        if left < 0 or right < 0:
            continue
        inside = []
        for following in lines[row + 1:]:
            edge = following[left:left + 1]
            if edge and edge in '└├┴┼':
                return inside
            if not edge or edge not in SIDES:
                break
            inside.append(following[left + 1:right])
    return None


def complete(lines, columns):
    """Whether the grid spans the actual width, from its top to its bottom edge."""
    closing = [line[columns - 1:columns] for line in lines]
    return ('┐' in closing and '┘' in closing[closing.index('┐'):]
            and any(line.startswith('└') for line in lines))
