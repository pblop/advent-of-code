#!/usr/bin/env bash

lang=$1
year=$2
day=$3

help() {
  echo "Usage: $0 <lang> <year> <day>"
  echo "  lang: The language to run the solution in"
  echo "  year: The year of the advent of code"
  echo "  day: The day of the advent of code"
}

check_args() {
  if [ -z "$lang" ]; then
    echo "Please provide a language"
    help
    exit 1
  fi

  if [ -z "$year" ]; then
    echo "Please provide a year"
    exit 1
    help
  fi

  if [ -z "$day" ]; then
    echo "Please provide a day"
    help
    exit 1
  fi
} 

check_args

echo "Generating day $day/$year in $lang"

if [ ! -d "template/$lang" ]; then
  echo "Template for $lang does not exist"
  exit 1
fi

cp -r "template/$lang" "solutions/$lang/$year/$day"
cd "solutions/$lang/$year/$day"

../../../tools/aoc_download $year $day