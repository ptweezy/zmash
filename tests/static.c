/*
 * A program that takes more than ours from the static library, see capi.sh: Rust puts functions like fmod() and the division of
 * 128-bit numbers into every one of them, and whatever these need has to be there, too.
 */
#include "zmash.h"
#include <math.h>

int main(int one, char **name)
{
	double five = fmod(one, 2) + fma(one, 2, 1) + cbrt(one);
#ifdef __SIZEOF_INT128__
	__extension__ typedef __int128 wide;
	five += (double)((wide)-one / one) + 1;
#endif
	return !(name && five == 5 && zmash_crc32(0, "a", 1) == 0xe8b7be43);
}
