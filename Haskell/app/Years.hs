module Years where

import Text.Printf
import System.IO

type Part = String -> String

data Day = Day {
    part1 :: Part,
    part2 :: Part
}

data Year = Year {
    number :: Int,
    days :: [Day]
}

runDays :: Int -> Int -> [Day] -> IO ()
runDays _ _ [] = return ()
runDays year dayNum (day:rest) = do
        _ <- runDay year dayNum day
        runDays year (dayNum + 1) rest

runDay :: Int -> Int -> Day -> IO ()
runDay year dayNum day = do
        input <- readInputFile year dayNum
        putStr $ "Day " <> (printf "%2d" dayNum) <> ":  Part 1:  " <> (printf "%12s" (p1 input))
        putStrLn $ "   Part 2: " <> (printf "%12s" (p2 input))
    where
        p1 input = (part1 day) input
        p2 input = (part2 day) input

runYear :: Year -> IO ()
runYear year = do
        putStrLn ("Year: " <> (show num))
        runDays num 1 $ days year
        return ()
    where num = number year

readInputFile :: Int -> Int -> IO String
readInputFile year day = do
        handle <- openFile fileName ReadMode
        contents <- hGetContents handle
        return contents
    where fileName = "../input/" <> (show year) <> "/" <> (printf "%02d" day) <> ".txt"
