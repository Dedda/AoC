module Year2015 where

import Geom
import Utils
import Years

import qualified Data.List as List

year :: Year
year = Year { number = 2015, days = [
    Day day1_1 day1_2,
    Day day2_1 day2_2
] }

day1_1 :: Part
day1_1 input = show $ sum $ map toValue line
    where
        toValue = \c -> case c of {'(' -> 1; _ -> -1} :: Int
        line = firstLine input

day1_2 :: Part
day1_2 input = show $ snd $ foldl folder start $ map toValue line
    where
        toValue = \c -> case c of {'(' -> 1; _ -> -1} :: Int
        line = firstLine input
        start = (0, 0) :: (Int, Int)
        folder = \(f, i) c -> if f < 0
            then (f, i)
            else (f + c, i + 1)

day2_1 :: Part
day2_1 input = show $ 2 * singleAreas + minAreas
    where
        boxes = map readBox $ lines input
        rawAreas = map areas boxes
        singleAreas = sum $ map sum rawAreas
        minAreas = sum $ map minimum rawAreas

day2_2 :: Part
day2_2 input = show $ (sum bow) + (sum ribbon)
    where
        boxes = map readBox $ lines input
        boxSides = map List.sort $ map sides boxes
        bow = map List.product boxSides
        ribbon = map (2 *) $ map sum $ map (take 2) boxSides