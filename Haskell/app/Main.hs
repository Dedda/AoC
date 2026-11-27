module Main (main) where

import Years
import qualified Year2015

main :: IO ()
main = mainLoop years

mainLoop :: [Year] -> IO ()
mainLoop [] = return ()
mainLoop (year:rest) = do
        _ <- runYear year
        mainLoop rest

years :: [Year]
years = [Year2015.year]

