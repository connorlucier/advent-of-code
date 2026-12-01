package main

import (
	"slices"
)

func part2(input []Coord) int {
	mapCoords(input)
	// var pairs []CoordPair
	// for i, c1 := range input {
	// 	for _, c2 := range input[i+1:] {
	// 		pairs = append(pairs, CoordPair{[2]Coord{c1, c2}, getArea(c1, c2)})
	// 	}
	// }

	// slices.SortFunc(pairs, func(a CoordPair, b CoordPair) int { return b.area - a.area })
	// getBorder(input)

	// for _, p := range pairs {
	// 	c1 := p.coords[0]
	// 	c3 := p.coords[1]
	// 	c2 := Coord{c1.x, c3.y}
	// 	c4 := Coord{c3.x, c1.y}

	// 	rect := []Coord{c1}
	// 	rect = append(rect, getSlice(c1, c2)...)
	// 	rect = append(rect, c2)
	// 	rect = append(rect, getSlice(c2, c3)...)
	// 	rect = append(rect, c3)
	// 	rect = append(rect, getSlice(c3, c4)...)
	// 	rect = append(rect, c4)
	// 	rect = append(rect, getSlice(c4, c1)...)

	// 	isValid := true
	// 	for _, c := range rect {
	// 		if !polygon[c] {
	// 			isValid = false
	// 			break
	// 		}
	// 	}

	// 	if isValid {
	// 		return p.area
	// 	}
	// }

	return 0
}

func mapCoords(input []Coord) (map[int]int, map[int]int) {
	// map to more manageable grid
	// intermediate points don't matter when . consider each edge length 1
	var xVals []int
	var yVals []int
	xMap := map[int]int{}
	yMap := map[int]int{}

	for _, c := range input {
		_, xExists := xMap[c.x]
		_, yExists := yMap[c.y]

		if !xExists {
			xVals = append(xVals, c.x)
		}
		if !yExists {
			yVals = append(yVals, c.y)
		}

		xMap[c.x] = 1
		yMap[c.y] = 1
	}

	slices.Sort(xVals)
	slices.Sort(yVals)

	for i, x := range xVals {
		xMap[x] = i
	}
	for i, y := range yVals {
		yMap[y] = i
	}

	return xMap, yMap
}

func getBorder(coords []Coord) map[Coord]bool {
	minX, maxX, minY, maxY := coords[0].x, coords[0].x, coords[0].y, coords[0].y

	result := map[Coord]bool{}
	for i, cur := range coords {
		if cur.x < minX {
			minX = cur.x
		}
		if cur.x > maxX {
			maxX = cur.x
		}
		if cur.y < minY {
			minY = cur.y
		}
		if cur.y > maxY {
			maxY = cur.y
		}

		result[cur] = true
		next := coords[(i+1)%len(coords)]
		for _, c := range getSlice(cur, next) {
			result[c] = true
		}
	}

	return result
}

func getSlice(c1 Coord, c2 Coord) []Coord {
	if c1.x != c2.x && c1.y != c2.y {
		panic("diagonals not allowed")
	}

	var result []Coord
	if c1.x == c2.x {
		minY := c1.y
		maxY := c2.y
		if c2.y < c1.y {
			minY = c2.y
			maxY = c1.y
		}

		for y := minY + 1; y < maxY; y++ {
			result = append(result, Coord{c1.x, y})
		}
	} else {
		minX := c1.x
		maxX := c2.x
		if c2.x < c1.x {
			minX = c2.x
			maxX = c1.x
		}

		for x := minX + 1; x < maxX; x++ {
			result = append(result, Coord{x, c1.y})
		}
	}

	return result
}

func pointInPolygon(vertices []Coord, border map[Coord]bool, c Coord) bool {
	if border[c] {
		return true
	}

	inside := false
	for i, cur := range vertices {
		next := vertices[(i+1)%len(vertices)]

		if cur.y == next.y {
			continue
		}

		if (cur.y > c.y) != (next.y > c.y) {
			intersect := cur.x + (c.y-cur.y)*(next.x-cur.x)/(next.y-cur.y)
			if c.x < intersect {
				inside = !inside
			}
		}
	}

	return inside
}
