Mobile first Web site displaying each part of muscle and Tendon of human.

## Part 1: Web layout
1) Right main pane a 3D model of the whole human model 
2) Left fixed menu is to describe the clicked, active muscle or Tendon with Chinese and English (having a toggle button of language)
3) Left fixed menu second lower part is the relative social media post links (eg: Threads.com, Instagram, Facebook, x.com, Web site links)
  these social media post or comments are grouped into categories by Tabs,
  - myth buster on how to train the muscle
  - clarification of misinformation (eg: https://www.threads.com/@hyz.physio/post/DbP26qdmgIx)
  - the real effective training method instead of causing wrong posture.

## Part 2: UI to add new URL of social media post 
it has a page to add new social media post link , which related to selected, or auto detect of which parts of  muscle and Tendon is talking about

this should categorize the video is about the training of muscle, or stretch , or pain relief or healing of wound.

## Part 3: Registered member
have a member system, require email to register

allow member to leave comment on the each part of the  muscle and Tendon part, aiming to share their experience or ask questions.
limit to 280 words each day.


Backend is Rust with Actix-Web
The database is SQLite and also can support of PostgreSQL (eg Supabase) later-on


## Part 4: Deployment

Be ready to deploy on CloudFlare work page with Supabase as database, render.com as the Rust running backend.


## Part 5: Attributions of open source software and assets resources

1. 3D model: https://dbarchive.biosciencedbc.jp/en/bodyparts3d/download.html
2. Human man model: https://github.com/Z-Anatomy/Models-of-human-anatomy
3. UI web reference: https://vector-3d-muscle.pages.dev/
4. 3D frontend implementation reference: https://github.com/25qi/muscle-3d-site
5. Frontend project to fetch the 3D muscle parts: https://github.com/JohanBellander/BodyExplorer (demo: https://johanbellander.github.io/BodyExplorer/)
6. CSS framework daisyUI : https://daisyui.com/llms.txt



Plan the whole project and write your plan into ./IMPLEMENTATION.md

