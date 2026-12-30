"""Var allt ligger: repot, den här mappen, och arbetsmappen med näten före och efter en bakning."""
import os, sys
sys.dont_write_bytecode = True
HAR = os.path.dirname(os.path.abspath(__file__))
ROT = os.path.dirname(os.path.dirname(os.path.dirname(HAR)))
ARB = os.environ.get("FOLK_ARBETE", ROT + "/target/folk")
