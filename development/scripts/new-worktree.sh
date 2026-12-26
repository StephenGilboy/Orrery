#!/usr/bin/env bash
# Gives a story a folder of its own: .worktrees/<branch>, on a new branch cut from main (D-109).
#   development/scripts/new-worktree.sh <ID> [--branch NAME]
# <ID> is a story on origin's main, such as PLAT-0005. The branch is the one that story names, or
# NAME. The script works on the repository it is in, wherever it is called from, and always makes
# the folder in the main checkout.
# Prints the folder. If anything is refused or fails, nothing is left behind and the exit code is 1.
# It also runs on macOS, so it keeps to bash 3.2.
set -euo pipefail
# With it, cd would look elsewhere too, and print where it went.
unset CDPATH
# In another language, a range such as a-z can hold more letters.
export LC_ALL=C

refuse() {
  echo "new-worktree.sh: $1" >&2
  exit 1
}

# Git also allows quotes, a $ and a ;, but the name is typed into other commands later.
allowed='^[A-Za-z0-9][A-Za-z0-9._/-]*$'
# What git takes for something else before it looks for a branch, or warns about.
taken='^((origin|refs|heads|tags|remotes)(/.*)?|([a-z]+_)?head|[0-9a-f]{40,})$'
check_name() {
  if ! [[ $branch =~ $allowed ]] || grep -qiE "$taken" <<< "$branch" \
    || ! git check-ref-format "refs/heads/$branch"; then
    refuse "$(printf %q "$branch") is not a name for a branch: letters, digits and . _ / -, and none that git uses itself"
  fi
}

usage="usage: new-worktree.sh <ID> [--branch NAME]"
id='' branch='' named=''
while [[ $# -gt 0 ]]; do
  if [[ $1 == --branch ]]; then
    if [[ $# -lt 2 || -n $named ]]; then refuse "$usage"; fi
    branch=$2 named=yes
    shift 2
  else
    if [[ -n $id ]]; then refuse "$usage"; fi
    # %q shows what a terminal would act on, and where the text ends.
    if ! [[ $1 =~ ^[A-Z]+-[0-9]{4}$ ]]; then refuse "$(printf %q "$1") is not a story id, such as PLAT-0005"; fi
    id=$1
    shift
  fi
done
if [[ -z $id ]]; then refuse "$usage"; fi
if [[ -n $named ]]; then check_name; fi

# A hook has git's variables set to the repository it runs for. A caller's settings may stay.
for name in $(git rev-parse --local-env-vars); do
  case $name in GIT_CONFIG_COUNT | GIT_CONFIG_PARAMETERS) ;; *) unset "$name" ;; esac
done
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)
cd "$here"
# The first worktree that git lists is the main checkout.
root=$(git worktree list --porcelain | sed -n '1s/^worktree //p') || refuse "this script is not in a git repository"
cd "$root"

# The commit of a branch on origin, or nothing. Origin also lists those that only end in this name.
on_origin() {
  git ls-remote origin "refs/heads/$1" | awk -v name="refs/heads/$1" '$2 == name {print $1}'
}

# The fetch writes no ref, since of two at once that write the same one, one fails.
main=$(on_origin main) \
  && git fetch --quiet --no-write-fetch-head --refmap= origin refs/heads/main \
  && git cat-file -e "$main^{commit}" || refuse "main can't be fetched"

folder=development/backlog/stories
story=$(git ls-tree --name-only "$main" "$folder/" | grep -E "^$folder/$id-[a-z0-9-]+\.md$" || true)
if [[ -z $story ]]; then refuse "main has no story $id"; fi
if [[ $story == *$'\n'* ]]; then refuse "main has more than one story $id"; fi
if [[ -z $named ]]; then
  branch=$(git show "$main:$story" | python3 -IB -c '
import sys
sys.path.append(sys.argv[1])
import front_matter
try:
    print(front_matter.read(sys.stdin.buffer.read()).get("branch", ""))
except front_matter.Unreadable as problem:
    sys.exit(f"{sys.argv[2]}: {problem}")
' "$here/lib" "$story") || refuse "the branch of $id can't be read"
  check_name
fi

path=$root/.worktrees/$branch
if git show-ref --verify --quiet "refs/heads/$branch"; then refuse "the branch $branch already exists"; fi
if git show-ref --verify --quiet "refs/tags/$branch"; then refuse "$branch is the name of a tag"; fi
if [[ -e $path || -L $path ]]; then refuse "$path already exists"; fi
records=$(git worktree list --porcelain)
if grep -qxF "worktree $path" <<< "$records"; then
  refuse "$path is gone, but git has it on record. To clear that: git worktree remove '$path'"
fi
# The nearest folder above the new one that is there already.
kept=''
parent=$path
while parent=$(dirname "$parent") && [[ $parent != "$root" ]]; do
  # Behind a link the new folder would be somewhere else, and in a worktree it would be in its way.
  if [[ -L $parent || -e $parent/.git || (-e $parent && ! -d $parent) ]]; then
    refuse "$parent is in the way: it is a link, a file or a worktree"
  fi
  if [[ -z $kept && -d $parent ]]; then kept=$parent; fi
done
pushed=$(on_origin "$branch") || refuse "origin can't be asked for its branches"
if [[ -n $pushed ]]; then
  refuse "the branch $branch already exists on origin. To carry on with it: git -C '$root' fetch origin $branch:$branch && git -C '$root' worktree add '$path' $branch"
fi

# The folder and the branch are each claimed in a step that fails if it is there. So of two calls at
# once one is refused, and a call takes back only what is its own.
own_folder='' own_branch='' interrupted=''
take_back() {
  if [[ -n $own_folder ]]; then
    # Forced twice, it also removes one that git had not finished, and still held locked. What is in
    # a folder that git has no record of is someone else's.
    git worktree remove --force --force "$path" 2> /dev/null || rmdir "$path" 2> /dev/null || true
    # When git fails by itself, it has often removed the folder already.
    if [[ -e $path || -L $path ]]; then
      echo "new-worktree.sh: $path is left, since it can't be removed or holds files of someone else" >&2
    fi
  fi
  if [[ -n $own_branch ]]; then
    # Only while it is where it was made. Otherwise it holds someone's Commit.
    git update-ref -d "refs/heads/$branch" "$main" || echo "new-worktree.sh: the branch $branch is left" >&2
  fi
  local parent=$path
  while parent=$(dirname "$parent") && [[ $parent != "${kept:-$root}" ]]; do
    rmdir "$parent" 2> /dev/null || break
  done
}
# Noted here and acted on below, an interruption can't fall between a claim and its note.
trap 'interrupted=yes' INT TERM HUP
trap take_back EXIT
mkdir -p "$(dirname "$path")" && mkdir "$path" || refuse "$path can't be made"
own_folder=yes
git update-ref "refs/heads/$branch" "$main" '' || refuse "the branch $branch can't be made"
own_branch=yes
git worktree add --quiet "$path" "$branch" || refuse "the worktree can't be made"
if [[ -n $interrupted ]]; then refuse "interrupted"; fi
echo "$path"
trap - EXIT
