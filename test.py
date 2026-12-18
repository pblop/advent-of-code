# the rust code is a mess at the moment, so i'm using this to implement the
# function and its inverse in python for now. exploratory.
import re

input = []
with open("./problems/2026/11/input.txt") as f:
  for line in f.readlines():
    # lets parse the line
    m = re.search(r"acc = (acc \+ )?(-?\d+)( - acc)?( if acc ([<>]) (-?\d+))?", line)
    is_negative = m[1] is None and m[3] is not None
    num = int(m[2])
    if_cond = None
    if_num = None
    if m[4] is not None:
      if_cond = m[5]
      if_num = int(m[6])
    input.append((is_negative, num, if_cond, if_num, line.strip()))


def calculate_stuff(inp):
  (is_negative, num, if_cond, if_num, line) = inp
  def do_cond(a: int, b: int):
    if if_cond is None:
      return True
    if if_cond == "<" and a < b:
      return True
    if if_cond == ">" and a > b:
      return True
    return False

  def do_cond_opposite(a: int, b: int):
    if if_cond is None:
      return True
    if if_cond == "<" and a >= b:
      return True
    if if_cond == ">" and a <= b:
      return True
    return False
  def do_cond_opposite_strict(a: int, b: int):
    if if_cond is None:
      return True
    if if_cond == "<" and a > b:
      return True
    if if_cond == ">" and a < b:
      return True
    return False

  print(f"({is_negative}, {num}, {if_cond}, {if_num}) = {line}")
  neg = -1 if is_negative else 1
  opposite_neg= 1 if is_negative else -1
  def direct(x: int): 
    return neg*x + num if do_cond(x, if_num) else x

  limit = neg*if_num+num if if_cond is not None else None
  def inverse(y: int):
    # print("inverse ", y)
    lizt = []
    if if_cond is None or do_cond_opposite(y, if_num):
      # print("first")
      lizt.append(y)

    # print(f"second question is: if_cond is not None = {if_cond is not None}")
    # print(f"                    not is_negative = {not is_negative} and do_cond(y, limit) = {do_cond(y, limit)}   = {not is_negative and do_cond(y, limit)}")
    # print(f"                    is_negative = {is_negative} and do_cond_opposite(y, limit) = {do_cond_opposite_strict(y, limit)}     = {is_negative and do_cond_opposite_strict(y, limit)}")
    if if_cond is not None and ((not is_negative and do_cond(y, limit) or (is_negative and do_cond_opposite_strict(y, limit)))):
      # print("second")
      lizt.append(neg * y + opposite_neg * num)

    return lizt
  
  return (line, direct, inverse, if_num, limit)
      
funcs = [calculate_stuff(inp) for inp in input]


for (line, direct, inverse, if_num, limit) in reversed(funcs):
  if limit is None:
    continue

  # check that x is contemplated in the inverse of f(f(x)) for a range of x values
  for x in range(if_num-1000, if_num+1000):
    y = direct(x)
    possible_xs = inverse(y)

    assert x in possible_xs, (f"Failed for x={x}, f({x})={y},"
      f"inverse_f(f({x}))={possible_xs} - Line {line}")
    #print(x, f(x))

  # check that all values of x returned by inverse_f(y) actually match f(x)=y for
  # a range of y values
  for y in range(limit-1000, limit+1000):
    possible_xs = inverse(y)
    for x in possible_xs:
      f_x = direct(x)
      assert y == f_x, (f"Failed for y={y}, inverse_f({y})={possible_xs}. Trying"
        f"x={x}, f({x})={f_x}. - Line {line}")
    #print(x, f(x))






# one function reversed

def f(x: int):
  if x < 2385:
    return 4769-x
  else:
    return x

def inverse_f(y: int):
  # return [4769-y, y]
  lizt = []
  if y > 4769-2385:
    lizt.append(4769-y)
  if y >= 2385:
    lizt.append(y)
  return lizt

# check that x is contemplated in the inverse of f(f(x)) for a range of x values
for x in range(2000, 2500):
  f_x = f(x)
  possible_xs = inverse_f(f_x)
  assert x in possible_xs, f"Failed for x={x}, f({x})={f_x}, inverse_f(f({x}))={possible_xs}"
  #print(x, f(x))

# check that all values of x returned by inverse_f(y) actually match f(x)=y for
# a range of y values
for y in range(1000, 5000):
  possible_xs = inverse_f(y)
  for x in possible_xs:
    f_x = f(x)
    assert y == f_x, f"Failed for y={y}, inverse_f({y})={possible_xs}. Trying x={x}, f({x})={f_x}"
  #print(x, f(x))



