module Year2026 where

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
        Day day2_1 day2_2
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
