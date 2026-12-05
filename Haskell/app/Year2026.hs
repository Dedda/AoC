module Year2026 where

import Geom
import Utils
import Years

import Data.Map.Strict (Map)
import qualified Data.Map.Strict as Map

import qualified Data.List as List

year :: Year
year = Year {
    number = 2026,
    days = [
        Day day1_1 day1_2,
        Day day2_1 day2_2,
        Day day3_1 day3_2,
        Day day4_1 day4_2
    ]
}

day1_1 :: Part
day1_1 input = show $ List.product first3
    where
        first3 = take 3 $ List.reverse $ sortedList input

day1_2 :: Part
day1_2 input = show $ List.product first3
    where
        first3 = take 3 $ sortedList input

countMap :: Map String Int
countMap = Map.empty

readMap :: String -> Map String Int
readMap input = mapped
    where
        nums = lines input
        inserter = \_new existing -> existing + 1
        folder = \hashMap num -> Map.insertWith (inserter) num 1 hashMap
        mapped = foldl folder countMap nums

sortedList :: String -> [Int]
sortedList input = parsed
    where
        listed = Map.toList $ readMap input
        sorter = \(_, a) (_, b) -> compare a b
        sorted = List.sortBy sorter listed
        parser = \(a, _) -> read a
        parsed = map parser sorted

day2_1 :: Part
day2_1 input = show $ (walk $ firstLine input) - 1

day2_2 :: Part
day2_2 input = show $ (walk sorted) - 1
    where
        antiPattern = rotate 1 pattern
        sorter a b = compare (List.elemIndex b antiPattern) (List.elemIndex a antiPattern)
        sorted = List.sortBy sorter $ firstLine input

pattern :: [Char]
pattern = "roygbv"

day2ColorCycle :: [Char]
day2ColorCycle = cycle pattern

walk :: [Char] -> Int
walk input = foldl step 1 input

step ::  Int -> Char ->Int
step pos c = pos + walked + 1
    where
        skipped = drop pos day2ColorCycle
        walked = length $ takeWhile (/= c) skipped

day3_1 :: Part
day3_1 input = show $ length filtered
    where
        forest = lines input
        size = length forest
        startPoints = [(Point2D x y) | x <- [0..size-1], y <- [0..size-1]]
        squares = concat $ map (squares3_1 size) startPoints
        checkPoint (Point2D x y) = ((forest !! y) !! x) == '#'
        check ((Point2D x1 y1), (Point2D x2 y2)) = all checkPoint [Point2D x1 y1, Point2D x1 y2, Point2D x2 y1, Point2D x2 y2]
        filtered = filter check squares

squares3_1 :: Int -> Point2D -> [(Point2D, Point2D)]
squares3_1 size origin@(Point2D x y) = map toSquare [1..(size - (max x y))-1]
    where
        toSquare s = (origin, (Point2D (x+s) (y+s)))

day3_2 :: Part
day3_2 input = show $ length filtered
    where
        forest = lines input
        size = length forest
        origins = [(Point2D x y) | x <- [0..size-1], y <- [0..size-1]]
        squares = concat $ map (squares3_2 size) origins
        checkPoint (Point2D x y) = ((forest !! y) !! x) == '#'
        check points = all checkPoint points
        filtered = filter check squares

squares3_2 :: Int -> Point2D -> [[Point2D]]
squares3_2 size (Point2D x y) = concat $ map squaresForSize areaSizes
    where
        maxSize = size - (max x y)
        areaSizes = [1..maxSize-1]
        squaresForSize areaSize = map (\offset -> [Point2D (x+offset) y, Point2D (x+areaSize) (y+offset), Point2D (x+areaSize-offset) (y+areaSize), Point2D x (y+areaSize-offset)]) [0..areaSize-1]

day4_1 :: Part
day4_1 input = show $ sum $ map leastCommands4 $ lines input

day4_2 :: Part
day4_2 input = show $ leastCommands4 $ concat $ lines input

leastCommands4 :: String -> Int
leastCommands4 input = head $ filter (isMatch4 input) [1..(length input)]

isMatch4 :: String -> Int -> Bool
isMatch4 input modLength = snd $ foldl matchFolder4 (start, True) (zip [0..] input)
    where
        start = take modLength (repeat '?')

matchFolder4 :: (String, Bool) -> (Int, Char) -> (String, Bool)
matchFolder4 (_, False) _ = ([], False)
matchFolder4 (chars, True) (i, c)
    | prev == '?'               = (replaced, True)
    | (c /= '?' && prev /= c)   = ([], False)
    | otherwise                 = (chars, True)
    where
        charIndex = mod i $ length chars
        prev = chars !! charIndex
        (part1, _:part2) = splitAt charIndex chars
        replaced = part1 ++ (c : part2)
