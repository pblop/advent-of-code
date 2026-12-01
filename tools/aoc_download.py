#!/usr/bin/env uv run
# /// script
# requires-python = ">=3.13"
# dependencies = [
#     "requests",
# ]
# ///

import os
import argparse
import sys

import requests

# Parse the command line arguments
parser = argparse.ArgumentParser()
parser.add_argument("year", type=int, help="the year of the puzzle",
                    choices=range(2015, 2024))
parser.add_argument("day", type=int, help="the day of the puzzle",
                    choices=range(1, 26))
args = parser.parse_args()

# Set the puzzle day
puzzle_day = args.day
puzzle_year = args.year

# Form the URL for the puzzle input
input_url = f"https://adventofcode.com/{puzzle_year}/day/{puzzle_day}/input"

# Set the session cookie in the request headers
cookie = os.environ.get("AOC_SESSION")
if not cookie:
  # Try to read the cookie from a file
  try:
    with open(".env", "r", encoding="utf-8") as cookie_file:
      lines = cookie_file.read().splitlines()
      # Find the line with the cookie
      for line in lines:
        if line.startswith("AOC_SESSION="):
          cookie = line.split("=")[1]
          break
      else:
        print("Error: AOC_SESSION environment variable not set, and .env file "
              "does not contain the cookie")
        sys.exit(1)
  except FileNotFoundError:
    print("Error: AOC_SESSION environment variable not set, and .env file not found")
    sys.exit(1)

headers = {"Cookie": f"session={cookie}"}

# Send a GET request to the input URL and save the response
print("Dowloading puzzle input...", end='', flush=True)
response = requests.get(input_url, headers=headers, timeout=120)

print("done", flush=True)
# Save the input to a file
print("Writing puzzle.in ...", end='', flush=True)
with open("input_private.txt", "w", encoding="utf-8") as input_file:
  input_file.write(response.text)
print("done", flush=True)
