// extending an array with a literal, reported
WMO_noRoadway = WMO_noRoadway + ["NonSteerable_Parachute_F", "RopeSegment"];

private _local = [1, 2];
_local = _local + [3];

// a different variable on the right, ignore
MY_array = OTHER_array + ["a"];

// prepending is not append, ignore
MY_array = ["a"] + MY_array;

// right hand side type is unknown, could be a number or string, ignore
_total = _total + _delta;
_text = _text + "more";
MY_array = MY_array + OTHER_array;

// not an addition, ignore
MY_array = [1, 2, 3];
MY_array append ["a"];

// single element literal should use pushBack, no temporary array needed
GVAR_gunList = GVAR_gunList + [_gun];
_local = _local + [_gunProfileEntry];

// right hand side is a variable known to be an array, reported
private _extra = [3, 4];
private _known = [1, 2];
_known = _known + _extra;

// right hand side is a command with a known array return, reported
_known = _known + (weapons player);

// right hand side is known to be a number, ignore
private _num = 5;
_total = _total + _num;

// extending an array with itself walks what it is extending, ignore
_known = _known + _known;
