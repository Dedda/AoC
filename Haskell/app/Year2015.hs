module Year2015 where

import Utils
import Years

year :: Year
year = Year { number = 2015, days = [Day day1_1 day1_2] }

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