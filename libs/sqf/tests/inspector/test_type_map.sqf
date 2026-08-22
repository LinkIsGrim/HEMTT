private _literalArray = [1, 2];
private _commandArray = weapons player;
// getPosATL returns an array, but the wiki gives its return type as Unknown, so this has to
// answer Unknown rather than No
private _staleWikiEntry = getPosATL player;
private _number = 1 + 2;
private _countIsNumber = count _literalArray;
private _string = "abc";
private _unmappedGlobal = SOME_UNDEFINED_GLOBAL;
private _ifWithoutElse = if (alive player) then {[1]};

[_literalArray, _commandArray, _staleWikiEntry, _number, _countIsNumber, _string, _unmappedGlobal, _ifWithoutElse]
