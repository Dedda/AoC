module Year2015 where

import Geom
import Utils
import Years

import qualified Data.List as List
import qualified Data.Set as Set
import qualified Data.List.Split as Split
import Data.ByteString (ByteString)
import qualified Data.ByteString.Char8 as C
import Data.ByteArray.Encoding
import qualified Crypto.Hash.MD5 as MD5

year :: Year
year = Year { number = 2015, days = [
    Day day1_1 day1_2,
    Day day2_1 day2_2,
    Day day3_1 day3_2,
    Day day4_1 day4_2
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

day3_1 :: Part
day3_1 input = show $ length unique
    where
        directions = map readDirection2D input
        start = (Point2D 0 0, [])
        folder = \(p, a) d -> (move2d d p, (p:a))
        (_, points) = foldl folder start directions
        unique = Set.fromList points

day3_2 :: Part
day3_2 input = show $ length unique
    where
        directions = Split.chunksOf 2 $ map readDirection2D (Utils.trim input)
        start = (Point2D 0 0, Point2D 0 0, [])
        folder = \(santa, robot, acc) [ds, dr] -> (move2d ds santa, move2d dr robot, (robot:santa:acc)) -- expecting input to always be correct
        (_, _, points) = foldl folder start directions
        unique = Set.fromList points

day4_1 :: Part
--day4_1 input = show $ (length filtered) + 1
day4_1 input = show $ countUntilHashWithPrefix "00000" input
--    where
--        nums = [0..] :: [Int]
--        line = firstLine input
--        hashed = map (\n -> md5Hash (line ++ (show n))) nums
--        fitting = List.isPrefixOf "00000"
--        filtered = List.takeWhile (not . fitting) hashed

day4_2 :: Part
day4_2 input = show $ countUntilHashWithPrefix "000000" input

countUntilHashWithPrefix :: String -> String -> Int
countUntilHashWithPrefix prefix input = length filtered
    where
        nums = [0..] :: [Int]
        line = firstLine input
        hashed = map (\n -> md5Hash (line ++ (show n))) nums
        fitting = List.isPrefixOf prefix
        filtered = List.takeWhile (not . fitting) hashed

md5Hash :: String -> String
md5Hash input = C.unpack hex
    where
        bytes = C.pack input      :: ByteString
        digest = MD5.hash bytes
        hex = convertToBase Base16 digest  :: ByteString