# A model that's kept next to the code

To only [tell of releases](#telling-of-releases), see below.

With this, a file in a repository is what a landscape is made of. A pull request says what would change, and once it's merged it's imported.
[github-actions.yml](github-actions.yml) and [gitlab-ci.yml](gitlab-ci.yml) are to be copied, and [landscape.yaml](landscape.yaml) is what a
model looks like. `excalipanel-sync` does the work. [What it does and says](../../../docs/architecture/api-jobs.md#from-a-build).

## Set it up

1. Have an image with `excalipanel-sync`: `docker build -f service/Dockerfile -t registry.example.com/excalipanel .` in this repository, and
   push it to where your builds can get it. It's the same one as for the server. No image is published
2. Make a landscape, or take one. Its id is in its address
3. Make two keys on the page of the organization, under **Programs**, both only for this landscape:
   - one that **only reads**, for pull requests
   - one for **admins**, for the import. It can do nothing in other landscapes
4. Put them where the comments at the top of the two files say. The one that imports is only for the main branch

## Try it first

Use a landscape of its own for that, which can be deleted afterwards. Or a proposal of the real one: with `--draft <id>` nothing changes but
the proposal, and a key that reads and changes is enough.

```bash
export EXCALIPANEL_ADDRESS=https://diagrams.example.com EXCALIPANEL_LANDSCAPE=<id>
read -rs EXCALIPANEL_KEY && export EXCALIPANEL_KEY
excalipanel-sync check landscape.yaml
excalipanel-sync diff landscape.yaml
excalipanel-sync import landscape.yaml
excalipanel-sync import landscape.yaml   # there's nothing to change
```

## What to know

- What's in the file is added and updated. **What's taken out of the file stays in the landscape**, as somebody may have put it on a diagram.
  Delete it there
- Diagrams are drawn in the app, and what's in the file doesn't change where things are
- Texts of the file are in the log of the build, so who can read that can read these
- A pull request from a fork gets no secrets, so it's only looked at whether the file is right by itself

## Check the code against the model

[github-check.yml](github-check.yml) and [gitlab-check.yml](gitlab-check.yml) look at each pull request with `excalipanel-cli`, which is in the same image.
They need no server and no key, as the model is in the repository: whether its [rules](../../../docs/architecture/code.md#rules) are kept, how much of the
model is in the code, and whether `CODEOWNERS` is as the model says. Everything is only read, and with GitHub without any network.

```bash
excalipanel-cli check                       # what a build would say
excalipanel-cli codeowners --write          # mends CODEOWNERS
excalipanel-cli diff excalipanel.yaml --server   # with a key: what a landscape would get from the file
```

These two files were read by a program that knows their format, and what they run was run by hand. No run at GitHub or GitLab was tried.

# Telling of releases

[releases-github-actions.yml](releases-github-actions.yml) and [releases-gitlab-ci.yml](releases-gitlab-ci.yml) tell a landscape what was brought
where, with one request. They need `curl` and `jq`, and no image. [What comes of that](../../../docs/architecture/releases-and-reviews.md).

1. Make a key on the page of the organization, under **Programs**, that **only tells of releases**, for this landscape only. It can't read anything,
   and can only change what it told of itself
2. Put the address, the landscape and the key where the comment at the top says, and write what it brings and to where at `OBJECTS` and `PLACE`
3. Push a tag. Running the same job once more tells of another release, and a request that's sent twice doesn't

If you'd rather have nothing in the pipeline, GitHub and GitLab can tell of releases and tags by themselves: on the page **Releases** of the app, an
admin makes an address for that. Such a one only says that something was released, and not whether bringing it there went well.
