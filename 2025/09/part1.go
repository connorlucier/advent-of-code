package main

import "slices"

func part1(red []Coord) int {
	var pairs []CoordPair
	for i, c1 := range red {
		for _, c2 := range red[i+1:] {
			pairs = append(pairs, CoordPair{[2]Coord{c1, c2}, getArea(c1, c2)})
		}
	}

	slices.SortFunc(pairs, func(a CoordPair, b CoordPair) int { return b.area - a.area })
	return pairs[0].area
}
