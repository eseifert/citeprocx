{-# LANGUAGE OverloadedStrings #-}

-- | Adapter for citeproc, the Haskell library that pandoc uses. Protocol: see
-- conformance/adapter/src/lib.rs.
--
-- It renders whole documents and single citations, but no edits. The calls are
-- those of the tests of the library. The locale files are part of the library.
module Main (main) where

import Citeproc
import Citeproc.CslJson (CslJson, renderCslJson)
import Control.Exception (SomeException, displayException, evaluate, try)
import Control.Monad (unless)
import Data.Aeson
import Data.Aeson.Types (parseEither)
import qualified Data.ByteString.Char8 as B
import qualified Data.ByteString.Lazy.Char8 as L
import Data.Text (Text)
import qualified Data.Text as T
import GHC.Clock (getMonotonicTimeNSec)
import System.IO (hFlush, isEOF, stdout)

data Job = Job
  { jobWork :: Text
  , jobStyle :: Text
  , jobCitations :: [Value]
  , jobBibliography :: Bool
  , jobAbbreviations :: Maybe Abbreviations
  , jobItems :: Value
  }

instance FromJSON Job where
  parseJSON = withObject "job" $ \o ->
    Job
      <$> o .: "work"
      <*> o .: "style"
      <*> o .: "citations"
      <*> o .:? "bibliography" .!= True
      <*> o .:? "abbreviations"
      <*> o .: "items"

-- | In a list, a citation can have its note number among its properties.
citationsOf :: Job -> Either String [Citation (CslJson Text)]
citationsOf job = case jobWork job of
  "clusters" -> mapM (parseEither parseJSON) (jobCitations job)
  "document" -> mapM (parseEither parseJSON . toJSON . (: [])) (jobCitations job)
  work -> Left $ "unsupported: " <> T.unpack work

render :: Job -> B.ByteString -> Either String (Maybe [Text], Maybe Text)
render job items = do
  parsed <- maybe (Left "dependent style") Right $ parseStyle (const Nothing) (jobStyle job)
  style <- either (Left . T.unpack . prettyCiteprocError) Right parsed
  references <- eitherDecodeStrict items
  citations <- citationsOf job
  let abbreviated = style{styleAbbreviations = jobAbbreviations job}
      result = citeproc defaultCiteprocOptions abbreviated Nothing references citations
      locale = mergeLocales Nothing abbreviated
      text part = case renderCslJson True locale part of
        "" -> "[CSL STYLE ERROR: reference with no printed form.]"
        shown -> shown
      entries = map (text . snd) (resultBibliography result)
      bibliography = T.concat $ "<div class=\"csl-bib-body\">\n" : map entry entries ++ ["</div>"]
      entry shown = "  <div class=\"csl-entry\">" <> shown <> "</div>\n"
  pure
    ( Just $ map text (resultCitations result)
    , if jobBibliography job && not (null entries) then Just bibliography else Nothing
    )

answer :: B.ByteString -> IO Value
answer line = case eitherDecodeStrict line of
  Left problem -> pure $ failure problem
  Right job -> do
    -- The library reads the references as text, which belongs to its work.
    let items = L.toStrict $ encode (jobItems job)
    _ <- evaluate $ B.length items + T.length (jobStyle job)
    start <- getMonotonicTimeNSec
    let rendered = render job{jobItems = Null} items
        size (citations, bibliography) =
          sum (maybe [] (map T.length) citations) + maybe 0 T.length bibliography
    -- Nothing is computed before somebody needs it.
    done <- try $ evaluate (either length size rendered)
    end <- getMonotonicTimeNSec
    pure $ case (done, rendered) of
      (Left problem, _) -> failure $ displayException (problem :: SomeException)
      (_, Left problem) -> failure problem
      (_, Right (citations, bibliography)) ->
        object
          [ "citations" .= citations
          , "bibliography" .= bibliography
          , "elapsed_us" .= (fromIntegral (end - start) / 1000 :: Double)
          ]
 where
  failure problem = object ["error" .= problem]

main :: IO ()
main = do
  done <- isEOF
  unless done $ do
    B.getLine >>= answer >>= L.putStrLn . encode
    hFlush stdout
    main
