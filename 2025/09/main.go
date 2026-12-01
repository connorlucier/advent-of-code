package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

func main() {
	input := parseInput()
	fmt.Println(part1(input), part2(input))
}

type Coord struct {
	x int
	y int
}

type CoordPair struct {
	coords [2]Coord
	area   int
}

func parseInput() []Coord {
	file, _ := os.Open("input.txt")
	scanner := bufio.NewScanner(file)
	defer file.Close()

	var result []Coord
	for scanner.Scan() {
		strs := strings.Split(scanner.Text(), ",")
		x, _ := strconv.Atoi(strs[0])
		y, _ := strconv.Atoi(strs[1])

		result = append(result, Coord{x, y})
	}

	return result
}

func abs(a int) int {
	if a < 0 {
		return -a
	}
	return a
}

func getArea(a Coord, b Coord) int {
	dX := abs(b.x-a.x) + 1
	dY := abs(b.y-a.y) + 1
	return dX * dY
}
