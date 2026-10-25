#!/bin/zsh
# strips.sh: the report's five strips, each the reference's frames over ours at the same time from
# the shot's cut (0007, 30 fps both) or from the section's start (0008: 24 fps over our 30), each
# tile 480 px wide. Out: target/tmp/golden/strips/*.png. Videos stay outside the repository
# (ADR 0014): $ATELIER_REFERENCES, default the repository's references/.
set -e
TOOLS=${0:A:h}
REPO=${TOOLS:h:h:h}
cd $REPO
REFS=${ATELIER_REFERENCES:-$REPO/references}
R7=$REFS/launch-film/0007-openai-introducing-gpt5/source.mp4
R8=$REFS/feature-launch/0008-claude-cowork/source.mp4
OUT=target/tmp/golden/strips
mkdir -p $OUT

# grab <video> <fps> <frame> <png>: one exact frame (its pts is frame/fps), 480 px wide.
grab() {
  local t=$(python3 -I -c "print(f'{$3 / $2 - 0.0004:.4f}')")
  ffmpeg -v error -ss $t -i $1 -frames:v 1 -vf "scale=480:-1" -y $4
}

# strip <ref> <ref fps> <ours> <our fps> <png> "<ref frames>" "<our frames>"
strip() {
  local tmp=$(mktemp -d $OUT/strip.XXXX) i=0
  for n in ${=6}; do grab $1 $2 $n $tmp/a$(printf %02d $i).png; i=$((i + 1)); done
  i=0
  for n in ${=7}; do grab $3 $4 $n $tmp/b$(printf %02d $i).png; i=$((i + 1)); done
  local cols=${#${=6}}
  ffmpeg -v error -i $tmp/a%02d.png -vf "tile=${cols}x1:padding=4:color=gray" -frames:v 1 -y $tmp/top.png
  ffmpeg -v error -i $tmp/b%02d.png -vf "tile=${cols}x1:padding=4:color=gray" -frames:v 1 -y $tmp/bottom.png
  ffmpeg -v error -i $tmp/top.png -i $tmp/bottom.png -filter_complex "[0][1]vstack" -y $5
  rm -r $tmp
}

O7=target/tmp/golden/0007/film.mp4
O8=target/tmp/golden/0008/film.mp4
# 0007: cuts at 174, 229, 364 (theirs) and 0, 57, 191 (ours).
strip $R7 30 $O7 30 $OUT/0007-s1.png "174 181 191 199 210 228" "0 7 17 25 36 56"
strip $R7 30 $O7 30 $OUT/0007-s2.png "229 243 252 255 270 291 312 363" "57 71 80 83 98 119 140 190"
strip $R7 30 $O7 30 $OUT/0007-s3.png "364 371 373 381 397 477" "191 198 200 208 224 305"
# 0008: 74.000 s is their frame 1776 and our 0.
strip $R8 24 $O8 30 $OUT/0008-slogan.png "1777 1784 1812 1836 1844 1850" "1 10 45 75 85 93"
strip $R8 24 $O8 30 $OUT/0008-lockup.png "1854 1860 1868 1870 1878 1935" "98 105 115 118 128 199"
ls -la $OUT
