using aoc_lib_cs;
using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;

namespace day_10;
internal class Program
{
	static async Task Main(string[] args)
	{
		string input = await Input.GetInput(2025, 10);

		List<string> states = new List<string>();
		List<List<List<int>>> toggles = new List<List<List<int>>>();
		List<int[]> joltages = new List<int[]>();

		List<string> lines = Input.ParseList(input, '\n');
		foreach (var line in lines)
		{
			List<List<int>> ts = new List<List<int>>();

			int bracket = line.IndexOf(']');
			states.Add(line.Substring(1, bracket - 1));


			int joltage = line.IndexOf('{');
			joltages.Add(Input.ParseIntList(line.Substring(joltage + 1, line.Length - joltage - 2), ',').ToArray());
			string toggleList = line.Substring(bracket + 2, joltage - bracket - 3);
			List<string> toggle = Input.ParseList(toggleList, ' ');
			foreach (var t in toggle)
			{
				ts.Add(Input.ParseIntList(t.Substring(1, t.Length - 2), ','));
			}

			toggles.Add(ts);
		}

		Console.WriteLine(solve1(states, toggles));
	}

	static int solve1(List<string> states, List<List<List<int>>> togglesList)
	{
		int total = 0;

		for (int i = 0; i < states.Count; i++)
		{
			char[] state = states[i].ToCharArray();
			List<List<int>> toggles = togglesList[i];

			char[] init = new char[state.Length];
			string initStr = "";
			for (int j = 0; j < init.Length; j++)
			{
				init[j] = '.';
				initStr += '.';
			}

			Queue<(char[], int)> queue = new Queue<(char[], int)>();
			Dictionary<string, int> seen = new Dictionary<string, int>();
			queue.Enqueue((init, 0));
			seen[initStr] = 0;

			string target = string.Empty;
			foreach (char c in state)
			{
				target += c;
			}

			while (queue.Count > 0)
			{
				(char[] current, int num) = queue.Dequeue();

				for (int t = 0; t < toggles.Count; t++)
				{
					char[] nc = new char[current.Length];
					Array.Copy(current, nc, current.Length);

					foreach (int c in toggles[t])
					{
						nc[c] = nc[c] == '#' ? '.' : '#';
					}

					string combination = "";
					foreach (char c in nc)
					{
						combination += c;
					}

					if (seen.ContainsKey(combination))
					{
						if (num + 1 < seen[combination])
						{
							seen[combination] = num + 1;
							queue.Enqueue((nc, num + 1));
							break;
						}
					}
					else
					{
						seen[combination] = num + 1;
						queue.Enqueue((nc, num + 1));
					}
				}
			}

			total += seen[target];
		}

		return total;
	}
}
