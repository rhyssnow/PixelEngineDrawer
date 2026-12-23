Currently all this project does is renders 2d images in a 3d environment, however, the idea for this is for it to be the tool I use to create 3d environments for the game I am working on, which uses a custom engine I call PixelEngine. The environments get saved as json files which can be parsed by both the game, but also (not yet) loaded by PixelEngineDrawer for editing. PixelEngine was originally 2d, so it will have to be changed to be compatible with this new format. The whole reason I am making the switch from 2d to 3d, is my want to change the environment of the game from bright and sunny to dark and dingy, however, dark and dingy environments require lighting, and that left me with 2 options: manually draw in lights (not happening), or build a lighting system. I chose the latter, however the issue with this is that a 2d top-down lighting system would sorta look wrong, since the system would have no idea about most the objects and they should interact with each other, thus, the switch to 3d. Another factor is that I feel like having an almost pop-up book aesthetic would look quite nice. I also believe that quite a few of the oddities and glitches currently in my game can better fixed under a 3d environment, as it is already trying to look 3d-ish and that makes things like hitboxes annoying to place, and they always feel like they are in the wrong spot.

To run it simply download the .zip file, unpack it, open the folder, and run the executable inside.

--CONTROLS-- 

When not clicked on any object:

W - move forward

S - move back

A - move left

D - move right

Shift - move down

Space - move up


When clicked on object:

W - move object back

S - move object forward

A - move object left

D - move object right

Shift - move object down

Space - move object up

Up/Down arrow - rotate object vertically

Left/Right arrow - rotate object horizontally

<img width="1920" height="1080" alt="2026-12-21-001236_hyprshot" src="https://github.com/user-attachments/assets/79e63972-7884-40f1-b53c-575e1037b75c" />
