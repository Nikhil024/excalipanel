# What runs in Kubernetes against the model

The model says what there is to be. A cluster knows what there is. Here one is held against the other: what runs and isn't in the model, what's in the model and doesn't run, and what's different.
**It only ever looks.** Nothing is changed in a cluster, and the model isn't changed by what was found: that's up to you, one thing at a time.

![What runs](screenshots/900-what-runs.png)
![The same in the dark](screenshots/900-what-runs-dark.png)

It's a part of the page **Environments**, under **What runs**. It works without a server, and without `kubectl`.

- [Looking](#looking): [with kubectl](#with-kubectl), [from a file](#from-a-file), [a cluster that the server asks](#a-cluster-that-the-server-asks), [a cluster that tells of itself](#a-cluster-that-tells-of-itself)
- [What's taken, and what isn't](#whats-taken-and-what-isnt), [how it's held against the model](#how-its-held-against-the-model), [what one can do](#what-one-can-do)
- [On diagrams](#on-diagrams), [at the command line and for programs](#at-the-command-line-and-for-programs), [limits](#limits), [how it's kept](#how-its-kept), [what was tried](#what-was-tried)

## Looking

**Look…** asks where from. What's found takes the place of what was found before in the cluster with the same name, so a landscape can have several clusters for one environment. What's older than what's there already is refused. Above the list it says when that was, and how.
It's not looked at again by itself, unless a server does it.

### With kubectl

If `kubectl` is installed on the computer, the app can ask it. **Which clusters does it know?** runs `kubectl config get-contexts`, and **Look** runs one `kubectl get` with the context that you chose:

```
kubectl get deployments,statefulsets,daemonsets,cronjobs,services,ingresses --context=… --all-namespaces --output=json --ignore-not-found=true --request-timeout=20s
```

![With kubectl](screenshots/907-with-kubectl.png)

- Nothing else is ever run: only `get` and `config`, with these words, and without a shell. It's never run because a project was opened, or because this window was
- It's looked for in the folders of `PATH` that are whole paths, so a program next to a project isn't taken for it
- What it asks with is up to your own settings of `kubectl`. If these start another program to sign in, that happens as it does in a terminal
- It's ended after a minute

### From a file

What `kubectl get deploy,sts,ds,cj,svc,ing -A -o json` wrote, as a file or pasted. Or manifests, as they're given to `kubectl apply`: these say how many there are to be, and not how many are ready.

![From a file](screenshots/906-looking.png)

In a browser this is the way that there is, besides what a server does.

### A cluster that the server asks

On a shared landscape an admin can give the address of a cluster with a token: **Clusters that the server asks…**. The server asks it every 5 minutes up to once a day. What it finds is there for everybody who may look at the landscape.

![A new cluster](screenshots/923-a-new-cluster.png)
![A cluster that the server asks](screenshots/909-clusters-of-the-server.png)

- **The token only has to read.** [`token-for-the-server.yaml`](../../service/examples/kubernetes/token-for-the-server.yaml) makes one that can do nothing else. It's [encrypted](#how-its-kept), never shown again, in no answer and no log, and only sent to the address that it was given for: with another address it has to be given anew
- **The address has to be on the internet**, as for [webhooks](api-events.md#where-it-can-be-sent). A cluster is often at home, next to the server. Then whoever runs the server lets it be asked, with `EXCALIPANEL_ASKS_INSIDE=https://192.168.1.10:6443`.
  That's another list than the one for webhooks, as it's one thing to send something there and another to read it
- A cluster that made its own certificates needs these in the field for it. Then only they count, and no others
- Only people who are admins do this, and never a key. The organization has to let other programs in
- If something goes wrong it's said at the cluster, and what was found last stays. If the token may not read all kinds, it says which

### A cluster that tells of itself

Nothing has to be opened for this: a small job in the cluster looks at it and tells the server. [The example](../../service/examples/kubernetes/README.md) has it with the least rights that do. It's the
[program for the command line](code.md#at-the-command-line), which is in the image of the server:

```
excalipanel-cli runs push --in-cluster --environment Live --cluster Home
```

The key for it only tells of releases and of what runs, and reads nothing.

## What's taken, and what isn't

| | |
|---|---|
| Deployments, StatefulSets | namespace, name, the images of the containers, `spec.replicas`, `status.readyReplicas` |
| DaemonSets | the same, with `desiredNumberScheduled` and `numberReady` |
| CronJobs | namespace, name, images, whether it's suspended |
| Services | namespace, name, ports, and what they lead to. That's told by labels, which are forgotten right after |
| Ingresses | namespace, name, hosts, and the services that they lead to |

**Environment variables, annotations, labels, volumes and Secrets aren't kept and aren't sent anywhere.** There's no place for them in what it's read into, and that happens on the computer that reads: yours, the cluster or the server.
Namespaces that begin with `kube-` belong to the cluster and are left out, unless they're named.

## How it's held against the model

Something that runs is known by what somebody said about it, or else by its name: the name of an app or a store, with or without the system before it, or with the namespace before it. `-` and a space are the same. If several things are called
that, none is taken. One that's known by its name says so, and **That's right** makes it certain.

| | |
|---|---|
| **As in the model** | It's known, it has an instance in this environment, and nothing is different |
| **Different** | There's no instance of it in this environment; or not as many are to run as the model says; or another version runs than the last [release](releases-and-reviews.md) was |
| **Only running** | Nobody knows what it is. Services and ingresses are only here if they lead to nothing else that was found |
| **Only in the model** | It has an instance in this environment, and nothing that was found is it. What's external or planned isn't missed |
| **Left out** | Somebody said why it doesn't belong in the model |

**How many**: what's to run of all that is this one, against its instances with those of their nodes. It's only compared if the model says a number somewhere. **The version** is what's behind the colon of an image. It has to be the one of
the last release that's live there, with or without a `v` before it. `latest` and an image that's only known by its digest say nothing, so nothing is compared. **Ready** is how many are ready of those that there are to be. That
one isn't ready is how it is just now, and no difference to the model.

![Another version runs](screenshots/901-another-version-runs.png)

## What one can do

- **It's…** says which object it is. That holds from then on, whatever it's called
- **Leave out**, with a reason. That can be taken back
- **Add it** makes an instance on the node where most of its kind from that namespace are, or on the one that you choose. If nobody knows it, also the app or the store, in the system that you choose. **Propose it** puts the same into a proposal
- **Have the model say how many**, if it has one instance
- **Note 2.36.1 as a release…**, if that's how it is

![Something only runs](screenshots/902-only-running.png)
![Left out with a reason](screenshots/903-left-out-with-a-reason.png)
![In a proposal](screenshots/905-in-a-proposal.png)

All of that is a change of the model like any other: one step to undo, told in the history, in proposals, and only for those who may change it.

## On diagrams

On a deployment diagram the button with the ring in the bar shows at each instance how many are ready of how many, and at each node the same of all that's on it. A ring is as full as there are ready ones. One with a cross has none, one with a line is turned off.
At the top it says when it was looked at, in red after a week. It's a way to look at the diagram: it isn't part of it, and isn't in pictures of it.

![Rings on a diagram](screenshots/908-rings-on-a-diagram.png)
![The same in the dark](screenshots/908-rings-on-a-diagram-dark.png)

[Dashboards](dashboards.md) have two numbers of this.

## At the command line and for programs

```
kubectl get deploy,sts,ds,cj,svc,ing -A -o json | excalipanel-cli runs --environment Live --exit-code
```

ends with 5 if something isn't as in the model. `--json` is for programs. Over the [API](api.md): `PUT /landscapes/{landscape}/runs` tells, `GET …/runs` lists what was found, and `GET …/runs/against` has the comparison.

| | Looks | Edits | Admin | Guest by link | Key that reads | that writes | that's for admins | that tells |
|---|---|---|---|---|---|---|---|---|
| See what runs | yes | yes | yes | no | yes | yes | yes | no |
| Tell what runs | no | yes | yes | no | no | yes | yes | yes |
| Forget what was found | no | yes | yes | no | no | yes | yes | no |
| See and change the clusters that the server asks | no | no | yes | no | no | no | no | no |

## Limits

| | |
|---|---|
| What `kubectl` wrote | 64 MB, manifests 4 MB |
| Things of one look | 5000. If there's more, or a cluster has more pages than are asked for, it says so |
| Clusters in a file, and told of a landscape | 30 |
| Clusters that the server asks | 10 for a landscape, with up to 20 namespaces each. 16 MB for each answer, 20 pages of each kind, 5 minutes in all, and 4 clusters at once, 2 of them of one organization |
| Images of one thing | 20 |

## How it's kept

What was found is beside the model: in a file as `looks`, and on a server in a table. So versions and proposals don't have it, and a file without it stays as it was. In a file each look is a step that can be undone. A file with one is of
[schema 3](contract.md#versions-of-the-format). What people said about it is in the environment, as `ties`, by `namespace/kind/name`. An older app keeps that without knowing it. It isn't in the [exchange format](exchange.md), and a copy of an
environment begins without.

Tokens are encrypted with a key that's made from the one in `webhooks.key`, in the data folder. That file is [in none of the backups](api-events.md#how-the-secret-is-kept), so a backup alone is of no use to anybody. If it's lost, give the tokens again.

Links for others never have any of this.

## What was tried

- `cargo test -p excalipanel-service --test world -- --ignored a_real_cluster_is_asked` with k3s 1.33 in Docker, and the account and token from `token-for-the-server.yaml`: the server asked it with its own certificates, and without them didn't trust
  it. `excalipanel-cli runs push --in-cluster` told the same with that account, from outside of the cluster. What the account may do is what's said above, by `kubectl auth can-i --list`
- The API of that cluster took all three examples in a dry run. **The job itself didn't run there**, as no container could be started in that one
- `cargo test --test architecture_outside -- --ignored` with the `kubectl` of k3s 1.33 and that cluster: its contexts, one look at all namespaces, and nothing of `kube-system`
- With 10,000 objects and 5000 things that run, in a build for tests on a busy computer: 80 ms until the list is there, and 12 ms for each frame after that
- Not tried: clusters of cloud providers and their ways to sign in, and `kubectl` on Windows and macOS
