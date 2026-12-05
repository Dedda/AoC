module Main (main) where

import Years
import qualified Year2015
import qualified Year2026

main :: IO ()
main = mainLoop years

mainLoop :: [Year] -> IO ()
mainLoop [] = return ()
mainLoop (year:rest) = do
        _ <- runYear year
        mainLoop rest

years :: [Year]
years = [
    Year2015.year,
    Year2026.year
    ]

