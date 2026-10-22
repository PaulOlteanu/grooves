#! /bin/bash

for i in {30..101}; do
  curl --json '{"session_token": "L9OJNiRtyDrNslAbO6DtNcMWkROShmubAdPAtWuVPyHT1klMnm5qTLCk92uiyh4B"}' "https://grooves-api.paulolteanu.ca/backfill/$i"
  echo "done $i"
done
