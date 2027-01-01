# A cluster that tells what runs in it

For [what runs against the model](../../../docs/architecture/what-runs.md), when the server of Excalipanel can't reach the cluster, or isn't to have a token for it. A small job in the
cluster looks every 15 minutes at what runs there and tells the server. Nothing has to be opened for that.

1. On the page of the organization on the server, under **Programs**, make a key that **only tells of releases and what runs**, for this landscape only. It can't read anything
2. Put what's in capitals in [`runs.yaml`](runs.yaml) in place: the address of the server, the id of the landscape, the name of the environment, and the image
3. ```bash
   kubectl create namespace excalipanel
   kubectl -n excalipanel create secret generic excalipanel-runs --from-literal=key=exk_...
   kubectl apply -f runs.yaml
   ```
4. To see whether it works: `kubectl -n excalipanel create job --from=cronjob/excalipanel-runs try` and `kubectl -n excalipanel logs job/try`

**What it may do**: `get` and `list`, and only for Deployments, StatefulSets, DaemonSets, CronJobs, Services and Ingresses. Not Secrets, not ConfigMaps, not Pods, and nothing that changes anything. What these
say of variables and annotations is passed over while it's read, before anything is sent: only names, images and counts leave the cluster.

For some namespaces only, use [`runs-in-one-namespace.yaml`](runs-in-one-namespace.yaml), whose rights are for that one alone.

**With a token for the server instead**: [`token-for-the-server.yaml`](token-for-the-server.yaml) makes an account with the same rights, for a server that asks the cluster by itself.
