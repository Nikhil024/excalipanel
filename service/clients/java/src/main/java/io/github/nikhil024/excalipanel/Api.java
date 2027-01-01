// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel;

import com.fasterxml.jackson.databind.JsonNode;
import io.github.nikhil024.excalipanel.model.*;
import java.util.List;
import java.util.Map;

/** Everything that can be asked for, in groups. Each answer has the revision of the landscape, if it's about one. */
public abstract class Api {
    abstract <T> Answer<T> one(Operation o, String[] places, Thing query, Object body, Options options, Class<T> gives);

    abstract <T> Answer<List<T>> many(Operation o, String[] places, Thing query, Object body, Options options, Class<T> item);

    abstract <T> Iterable<T> all(Operation o, String[] places, Thing query, Options options, Class<T> item);

    record Operation(String method, String path, String body) {}

    public final BoardsApi boards = new BoardsApi();
    public final BreachesApi breaches = new BreachesApi();
    public final CatalogApi catalog = new CatalogApi();
    public final ChannelsApi channels = new ChannelsApi();
    public final CommentsApi comments = new CommentsApi();
    public final ConnectionsApi connections = new ConnectionsApi();
    public final ContractsApi contracts = new ContractsApi();
    public final DashboardsApi dashboards = new DashboardsApi();
    public final DecisionsApi decisions = new DecisionsApi();
    public final DeliveryApi delivery = new DeliveryApi();
    public final DeploymentsApi deployments = new DeploymentsApi();
    public final DiagramGroupsApi diagramGroups = new DiagramGroupsApi();
    public final DiagramsApi diagrams = new DiagramsApi();
    public final DocumentsApi documents = new DocumentsApi();
    public final DomainsApi domains = new DomainsApi();
    public final DraftsApi drafts = new DraftsApi();
    public final EnvironmentsApi environments = new EnvironmentsApi();
    public final ExportsApi exports = new ExportsApi();
    public final FindingsApi findings = new FindingsApi();
    public final FlowsApi flows = new FlowsApi();
    public final HistoryApi history = new HistoryApi();
    public final ImportsApi imports = new ImportsApi();
    public final InvitationsApi invitations = new InvitationsApi();
    public final JobsApi jobs = new JobsApi();
    public final LandscapeTechnologiesApi landscapeTechnologies = new LandscapeTechnologiesApi();
    public final LandscapesApi landscapes = new LandscapesApi();
    public final LinksApi links = new LinksApi();
    public final MembersApi members = new MembersApi();
    public final MemoriesApi memories = new MemoriesApi();
    public final ObjectsApi objects = new ObjectsApi();
    public final OrganizationHistoryApi organizationHistory = new OrganizationHistoryApi();
    public final OrganizationStatisticsApi organizationStatistics = new OrganizationStatisticsApi();
    public final OrganizationsApi organizations = new OrganizationsApi();
    public final PicturesApi pictures = new PicturesApi();
    public final ReleasesApi releases = new ReleasesApi();
    public final RepliesApi replies = new RepliesApi();
    public final RepositoriesApi repositories = new RepositoriesApi();
    public final RevertsApi reverts = new RevertsApi();
    public final ReviewRulesApi reviewRules = new ReviewRulesApi();
    public final ReviewsApi reviews = new ReviewsApi();
    public final RulesApi rules = new RulesApi();
    public final RunsApi runs = new RunsApi();
    public final SearchApi search = new SearchApi();
    public final StatisticsApi statistics = new StatisticsApi();
    public final TagGroupsApi tagGroups = new TagGroupsApi();
    public final TagsApi tags = new TagsApi();
    public final TasksApi tasks = new TasksApi();
    public final TeamsApi teams = new TeamsApi();
    public final TechnologiesApi technologies = new TechnologiesApi();
    public final VersionsApi versions = new VersionsApi();
    public final WebhookEventsApi webhookEvents = new WebhookEventsApi();
    public final WebhooksApi webhooks = new WebhooksApi();
    public final WorkApi work = new WorkApi();

    public final class BoardsApi {

        /** Adds a board: an empty one, or with an Excalidraw drawing. Needs a key that can write. */
        public Answer<BoardInfo> create(NewBoardFields body) {
            return Api.this.one(new Operation("POST", "/boards", "application/json"), new String[] {}, null, body, Options.NONE, BoardInfo.class);
        }

        /** Adds a board: an empty one, or with an Excalidraw drawing. Needs a key that can write. */
        public Answer<BoardInfo> create(NewBoardFields body, Options options) {
            return Api.this.one(new Operation("POST", "/boards", "application/json"), new String[] {}, null, body, options, BoardInfo.class);
        }

        /** Takes a board away from everybody. It needs a key for admins, or the one that made it. For 30 days people can have it back. Needs a key that can write. */
        public Answer<Void> delete(String board) {
            return Api.this.one(new Operation("DELETE", "/boards/{board}", null), new String[] {board}, null, null, Options.NONE, Void.class);
        }

        /** Takes a board away from everybody. It needs a key for admins, or the one that made it. For 30 days people can have it back. Needs a key that can write. */
        public Answer<Void> delete(String board, Options options) {
            return Api.this.one(new Operation("DELETE", "/boards/{board}", null), new String[] {board}, null, null, options, Void.class);
        }

        /** Gives what's on a board as an Excalidraw file, with its images. Objects of landscapes are boxes with their names. Needs a key that can read. */
        public Answer<byte[]> drawing(String board) {
            return Api.this.one(new Operation("GET", "/boards/{board}/drawing", null), new String[] {board}, null, null, Options.NONE, byte[].class);
        }

        /** Gives what's on a board as an Excalidraw file, with its images. Objects of landscapes are boxes with their names. Needs a key that can read. */
        public Answer<byte[]> drawing(String board, Options options) {
            return Api.this.one(new Operation("GET", "/boards/{board}/drawing", null), new String[] {board}, null, null, options, byte[].class);
        }

        /** Gives a board, without what's drawn on it. Needs a key that can read. */
        public Answer<BoardInfo> get(String board) {
            return Api.this.one(new Operation("GET", "/boards/{board}", null), new String[] {board}, null, null, Options.NONE, BoardInfo.class);
        }

        /** Gives a board, without what's drawn on it. Needs a key that can read. */
        public Answer<BoardInfo> get(String board, Options options) {
            return Api.this.one(new Operation("GET", "/boards/{board}", null), new String[] {board}, null, null, options, BoardInfo.class);
        }

        /** Lists the boards that the key is for. Needs a key that can read. */
        public Answer<BoardInfoPage> list() {
            return Api.this.one(new Operation("GET", "/boards", null), new String[] {}, null, null, Options.NONE, BoardInfoPage.class);
        }

        /** Lists the boards that the key is for. Needs a key that can read. */
        public Answer<BoardInfoPage> list(BoardsListQuery query) {
            return Api.this.one(new Operation("GET", "/boards", null), new String[] {}, query, null, Options.NONE, BoardInfoPage.class);
        }

        /** Lists the boards that the key is for. Needs a key that can read. */
        public Answer<BoardInfoPage> list(Options options) {
            return Api.this.one(new Operation("GET", "/boards", null), new String[] {}, null, null, options, BoardInfoPage.class);
        }

        /** Lists the boards that the key is for. Needs a key that can read. */
        public Answer<BoardInfoPage> list(BoardsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/boards", null), new String[] {}, query, null, options, BoardInfoPage.class);
        }

        /** Lists the boards that the key is for. Needs a key that can read. */
        public Iterable<BoardInfo> all() {
            return Api.this.all(new Operation("GET", "/boards", null), new String[] {}, null, Options.NONE, BoardInfo.class);
        }

        /** Lists the boards that the key is for. Needs a key that can read. */
        public Iterable<BoardInfo> all(BoardsListQuery query) {
            return Api.this.all(new Operation("GET", "/boards", null), new String[] {}, query, Options.NONE, BoardInfo.class);
        }
    }

    public final class BreachesApi {

        /** Lists what isn't as the rules about the model want it, the most severe first. Those about code need the code: see excalipanel-cli. Needs a key that can read. */
        public Answer<BreachPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/breaches", null), new String[] {landscape}, null, null, Options.NONE, BreachPage.class);
        }

        /** Lists what isn't as the rules about the model want it, the most severe first. Those about code need the code: see excalipanel-cli. Needs a key that can read. */
        public Answer<BreachPage> list(String landscape, BreachesListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/breaches", null), new String[] {landscape}, query, null, Options.NONE, BreachPage.class);
        }

        /** Lists what isn't as the rules about the model want it, the most severe first. Those about code need the code: see excalipanel-cli. Needs a key that can read. */
        public Answer<BreachPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/breaches", null), new String[] {landscape}, null, null, options, BreachPage.class);
        }

        /** Lists what isn't as the rules about the model want it, the most severe first. Those about code need the code: see excalipanel-cli. Needs a key that can read. */
        public Answer<BreachPage> list(String landscape, BreachesListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/breaches", null), new String[] {landscape}, query, null, options, BreachPage.class);
        }

        /** Lists what isn't as the rules about the model want it, the most severe first. Those about code need the code: see excalipanel-cli. Needs a key that can read. */
        public Iterable<Breach> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/breaches", null), new String[] {landscape}, null, Options.NONE, Breach.class);
        }

        /** Lists what isn't as the rules about the model want it, the most severe first. Those about code need the code: see excalipanel-cli. Needs a key that can read. */
        public Iterable<Breach> all(String landscape, BreachesListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/breaches", null), new String[] {landscape}, query, Options.NONE, Breach.class);
        }

        /** Says how each rule came out, and what was looked at. Needs a key that can read. */
        public Answer<RulesSummary> summary(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/breaches/summary", null), new String[] {landscape}, null, null, Options.NONE, RulesSummary.class);
        }

        /** Says how each rule came out, and what was looked at. Needs a key that can read. */
        public Answer<RulesSummary> summary(String landscape, BreachesSummaryQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/breaches/summary", null), new String[] {landscape}, query, null, Options.NONE, RulesSummary.class);
        }

        /** Says how each rule came out, and what was looked at. Needs a key that can read. */
        public Answer<RulesSummary> summary(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/breaches/summary", null), new String[] {landscape}, null, null, options, RulesSummary.class);
        }

        /** Says how each rule came out, and what was looked at. Needs a key that can read. */
        public Answer<RulesSummary> summary(String landscape, BreachesSummaryQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/breaches/summary", null), new String[] {landscape}, query, null, options, RulesSummary.class);
        }
    }

    public final class CatalogApi {

        /** Gives a technology that everybody can use. Needs a key that can read. */
        public Answer<CatalogTechnology> get(String technology) {
            return Api.this.one(new Operation("GET", "/technologies/{technology}", null), new String[] {technology}, null, null, Options.NONE, CatalogTechnology.class);
        }

        /** Gives a technology that everybody can use. Needs a key that can read. */
        public Answer<CatalogTechnology> get(String technology, Options options) {
            return Api.this.one(new Operation("GET", "/technologies/{technology}", null), new String[] {technology}, null, null, options, CatalogTechnology.class);
        }

        /** Lists the technologies that everybody can use, by name. Needs a key that can read. */
        public Answer<CatalogTechnologyPage> list() {
            return Api.this.one(new Operation("GET", "/technologies", null), new String[] {}, null, null, Options.NONE, CatalogTechnologyPage.class);
        }

        /** Lists the technologies that everybody can use, by name. Needs a key that can read. */
        public Answer<CatalogTechnologyPage> list(CatalogListQuery query) {
            return Api.this.one(new Operation("GET", "/technologies", null), new String[] {}, query, null, Options.NONE, CatalogTechnologyPage.class);
        }

        /** Lists the technologies that everybody can use, by name. Needs a key that can read. */
        public Answer<CatalogTechnologyPage> list(Options options) {
            return Api.this.one(new Operation("GET", "/technologies", null), new String[] {}, null, null, options, CatalogTechnologyPage.class);
        }

        /** Lists the technologies that everybody can use, by name. Needs a key that can read. */
        public Answer<CatalogTechnologyPage> list(CatalogListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/technologies", null), new String[] {}, query, null, options, CatalogTechnologyPage.class);
        }

        /** Lists the technologies that everybody can use, by name. Needs a key that can read. */
        public Iterable<CatalogTechnology> all() {
            return Api.this.all(new Operation("GET", "/technologies", null), new String[] {}, null, Options.NONE, CatalogTechnology.class);
        }

        /** Lists the technologies that everybody can use, by name. Needs a key that can read. */
        public Iterable<CatalogTechnology> all(CatalogListQuery query) {
            return Api.this.all(new Operation("GET", "/technologies", null), new String[] {}, query, Options.NONE, CatalogTechnology.class);
        }

        /** Gives the picture of a technology that all organizations here have. Needs a key that can read. */
        public Answer<byte[]> picture(String technology) {
            return Api.this.one(new Operation("GET", "/technologies/{technology}/picture", null), new String[] {technology}, null, null, Options.NONE, byte[].class);
        }

        /** Gives the picture of a technology that all organizations here have. Needs a key that can read. */
        public Answer<byte[]> picture(String technology, Options options) {
            return Api.this.one(new Operation("GET", "/technologies/{technology}/picture", null), new String[] {technology}, null, null, options, byte[].class);
        }
    }

    public final class ChannelsApi {

        /** Adds a channel. Needs a key that can write. */
        public Answer<Channel> create(String landscape, NewChannel body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/channels", "application/json"), new String[] {landscape}, null, body, Options.NONE, Channel.class);
        }

        /** Adds a channel. Needs a key that can write. */
        public Answer<Channel> create(String landscape, NewChannel body, ChannelsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/channels", "application/json"), new String[] {landscape}, query, body, Options.NONE, Channel.class);
        }

        /** Adds a channel. Needs a key that can write. */
        public Answer<Channel> create(String landscape, NewChannel body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/channels", "application/json"), new String[] {landscape}, null, body, options, Channel.class);
        }

        /** Adds a channel. Needs a key that can write. */
        public Answer<Channel> create(String landscape, NewChannel body, ChannelsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/channels", "application/json"), new String[] {landscape}, query, body, options, Channel.class);
        }

        /** Deletes a channel. What puts something in and takes something out stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String channel) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/channels/{channel}", null), new String[] {landscape, channel}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a channel. What puts something in and takes something out stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String channel, ChannelsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/channels/{channel}", null), new String[] {landscape, channel}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a channel. What puts something in and takes something out stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String channel, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/channels/{channel}", null), new String[] {landscape, channel}, null, null, options, Void.class);
        }

        /** Deletes a channel. What puts something in and takes something out stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String channel, ChannelsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/channels/{channel}", null), new String[] {landscape, channel}, query, null, options, Void.class);
        }

        /** Gives a channel. Needs a key that can read. */
        public Answer<Channel> get(String landscape, String channel) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/channels/{channel}", null), new String[] {landscape, channel}, null, null, Options.NONE, Channel.class);
        }

        /** Gives a channel. Needs a key that can read. */
        public Answer<Channel> get(String landscape, String channel, ChannelsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/channels/{channel}", null), new String[] {landscape, channel}, query, null, Options.NONE, Channel.class);
        }

        /** Gives a channel. Needs a key that can read. */
        public Answer<Channel> get(String landscape, String channel, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/channels/{channel}", null), new String[] {landscape, channel}, null, null, options, Channel.class);
        }

        /** Gives a channel. Needs a key that can read. */
        public Answer<Channel> get(String landscape, String channel, ChannelsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/channels/{channel}", null), new String[] {landscape, channel}, query, null, options, Channel.class);
        }

        /** Lists the channels that messages go through, by name. Needs a key that can read. */
        public Answer<ChannelPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/channels", null), new String[] {landscape}, null, null, Options.NONE, ChannelPage.class);
        }

        /** Lists the channels that messages go through, by name. Needs a key that can read. */
        public Answer<ChannelPage> list(String landscape, ChannelsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/channels", null), new String[] {landscape}, query, null, Options.NONE, ChannelPage.class);
        }

        /** Lists the channels that messages go through, by name. Needs a key that can read. */
        public Answer<ChannelPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/channels", null), new String[] {landscape}, null, null, options, ChannelPage.class);
        }

        /** Lists the channels that messages go through, by name. Needs a key that can read. */
        public Answer<ChannelPage> list(String landscape, ChannelsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/channels", null), new String[] {landscape}, query, null, options, ChannelPage.class);
        }

        /** Lists the channels that messages go through, by name. Needs a key that can read. */
        public Iterable<Channel> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/channels", null), new String[] {landscape}, null, Options.NONE, Channel.class);
        }

        /** Lists the channels that messages go through, by name. Needs a key that can read. */
        public Iterable<Channel> all(String landscape, ChannelsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/channels", null), new String[] {landscape}, query, Options.NONE, Channel.class);
        }

        /** Changes some fields of a channel. Needs a key that can write. */
        public Answer<Channel> update(String landscape, String channel, ChannelFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/channels/{channel}", "application/json"), new String[] {landscape, channel}, null, body, Options.NONE, Channel.class);
        }

        /** Changes some fields of a channel. Needs a key that can write. */
        public Answer<Channel> update(String landscape, String channel, ChannelFields body, ChannelsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/channels/{channel}", "application/json"), new String[] {landscape, channel}, query, body, Options.NONE, Channel.class);
        }

        /** Changes some fields of a channel. Needs a key that can write. */
        public Answer<Channel> update(String landscape, String channel, ChannelFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/channels/{channel}", "application/json"), new String[] {landscape, channel}, null, body, options, Channel.class);
        }

        /** Changes some fields of a channel. Needs a key that can write. */
        public Answer<Channel> update(String landscape, String channel, ChannelFields body, ChannelsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/channels/{channel}", "application/json"), new String[] {landscape, channel}, query, body, options, Channel.class);
        }
    }

    public final class CommentsApi {

        /** Comments on a diagram or on something that's on it. Whoever is mentioned hears of it. Needs a key that can write. */
        public Answer<Comment> create(String landscape, NewComment body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/comments", "application/json"), new String[] {landscape}, null, body, Options.NONE, Comment.class);
        }

        /** Comments on a diagram or on something that's on it. Whoever is mentioned hears of it. Needs a key that can write. */
        public Answer<Comment> create(String landscape, NewComment body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/comments", "application/json"), new String[] {landscape}, null, body, options, Comment.class);
        }

        /** Deletes a comment with its answers. If others answered, only a key for admins can. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String comment) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/comments/{comment}", null), new String[] {landscape, comment}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a comment with its answers. If others answered, only a key for admins can. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String comment, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/comments/{comment}", null), new String[] {landscape, comment}, null, null, options, Void.class);
        }

        /** Gives a comment. Needs a key that can read. */
        public Answer<Comment> get(String landscape, String comment) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/comments/{comment}", null), new String[] {landscape, comment}, null, null, Options.NONE, Comment.class);
        }

        /** Gives a comment. Needs a key that can read. */
        public Answer<Comment> get(String landscape, String comment, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/comments/{comment}", null), new String[] {landscape, comment}, null, null, options, Comment.class);
        }

        /** Lists comments, the newest first. Needs a key that can read. */
        public Answer<CommentPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/comments", null), new String[] {landscape}, null, null, Options.NONE, CommentPage.class);
        }

        /** Lists comments, the newest first. Needs a key that can read. */
        public Answer<CommentPage> list(String landscape, CommentsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/comments", null), new String[] {landscape}, query, null, Options.NONE, CommentPage.class);
        }

        /** Lists comments, the newest first. Needs a key that can read. */
        public Answer<CommentPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/comments", null), new String[] {landscape}, null, null, options, CommentPage.class);
        }

        /** Lists comments, the newest first. Needs a key that can read. */
        public Answer<CommentPage> list(String landscape, CommentsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/comments", null), new String[] {landscape}, query, null, options, CommentPage.class);
        }

        /** Lists comments, the newest first. Needs a key that can read. */
        public Iterable<Comment> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/comments", null), new String[] {landscape}, null, Options.NONE, Comment.class);
        }

        /** Lists comments, the newest first. Needs a key that can read. */
        public Iterable<Comment> all(String landscape, CommentsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/comments", null), new String[] {landscape}, query, Options.NONE, Comment.class);
        }

        /** Lists the people who may look at a landscape, and so can be mentioned. Needs a key that can read. */
        public Answer<ReaderPage> readers(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/readers", null), new String[] {landscape}, null, null, Options.NONE, ReaderPage.class);
        }

        /** Lists the people who may look at a landscape, and so can be mentioned. Needs a key that can read. */
        public Answer<ReaderPage> readers(String landscape, CommentsReadersQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/readers", null), new String[] {landscape}, query, null, Options.NONE, ReaderPage.class);
        }

        /** Lists the people who may look at a landscape, and so can be mentioned. Needs a key that can read. */
        public Answer<ReaderPage> readers(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/readers", null), new String[] {landscape}, null, null, options, ReaderPage.class);
        }

        /** Lists the people who may look at a landscape, and so can be mentioned. Needs a key that can read. */
        public Answer<ReaderPage> readers(String landscape, CommentsReadersQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/readers", null), new String[] {landscape}, query, null, options, ReaderPage.class);
        }

        /** Lists the people who may look at a landscape, and so can be mentioned. Needs a key that can read. */
        public Iterable<Reader> readersAll(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/readers", null), new String[] {landscape}, null, Options.NONE, Reader.class);
        }

        /** Lists the people who may look at a landscape, and so can be mentioned. Needs a key that can read. */
        public Iterable<Reader> readersAll(String landscape, CommentsReadersQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/readers", null), new String[] {landscape}, query, Options.NONE, Reader.class);
        }

        /** Resolves a comment or opens it again, or changes what it says, where it is, or its category. Needs a key that can write. */
        public Answer<Comment> update(String landscape, String comment, CommentFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/comments/{comment}", "application/json"), new String[] {landscape, comment}, null, body, Options.NONE, Comment.class);
        }

        /** Resolves a comment or opens it again, or changes what it says, where it is, or its category. Needs a key that can write. */
        public Answer<Comment> update(String landscape, String comment, CommentFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/comments/{comment}", "application/json"), new String[] {landscape, comment}, null, body, options, Comment.class);
        }
    }

    public final class ConnectionsApi {

        /** Connects two objects. Needs a key that can write. */
        public Answer<Connection> create(String landscape, NewConnection body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/connections", "application/json"), new String[] {landscape}, null, body, Options.NONE, Connection.class);
        }

        /** Connects two objects. Needs a key that can write. */
        public Answer<Connection> create(String landscape, NewConnection body, ConnectionsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/connections", "application/json"), new String[] {landscape}, query, body, Options.NONE, Connection.class);
        }

        /** Connects two objects. Needs a key that can write. */
        public Answer<Connection> create(String landscape, NewConnection body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/connections", "application/json"), new String[] {landscape}, null, body, options, Connection.class);
        }

        /** Connects two objects. Needs a key that can write. */
        public Answer<Connection> create(String landscape, NewConnection body, ConnectionsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/connections", "application/json"), new String[] {landscape}, query, body, options, Connection.class);
        }

        /** Gives a table with a row for each connection. Needs a key that can read. */
        public Answer<byte[]> csv(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections.csv", null), new String[] {landscape}, null, null, Options.NONE, byte[].class);
        }

        /** Gives a table with a row for each connection. Needs a key that can read. */
        public Answer<byte[]> csv(String landscape, ConnectionsCsvQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections.csv", null), new String[] {landscape}, query, null, Options.NONE, byte[].class);
        }

        /** Gives a table with a row for each connection. Needs a key that can read. */
        public Answer<byte[]> csv(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections.csv", null), new String[] {landscape}, null, null, options, byte[].class);
        }

        /** Gives a table with a row for each connection. Needs a key that can read. */
        public Answer<byte[]> csv(String landscape, ConnectionsCsvQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections.csv", null), new String[] {landscape}, query, null, options, byte[].class);
        }

        /** Deletes a connection. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String connection) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/connections/{connection}", null), new String[] {landscape, connection}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a connection. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String connection, ConnectionsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/connections/{connection}", null), new String[] {landscape, connection}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a connection. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String connection, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/connections/{connection}", null), new String[] {landscape, connection}, null, null, options, Void.class);
        }

        /** Deletes a connection. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String connection, ConnectionsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/connections/{connection}", null), new String[] {landscape, connection}, query, null, options, Void.class);
        }

        /** Gives a connection. Needs a key that can read. */
        public Answer<Connection> get(String landscape, String connection) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections/{connection}", null), new String[] {landscape, connection}, null, null, Options.NONE, Connection.class);
        }

        /** Gives a connection. Needs a key that can read. */
        public Answer<Connection> get(String landscape, String connection, ConnectionsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections/{connection}", null), new String[] {landscape, connection}, query, null, Options.NONE, Connection.class);
        }

        /** Gives a connection. Needs a key that can read. */
        public Answer<Connection> get(String landscape, String connection, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections/{connection}", null), new String[] {landscape, connection}, null, null, options, Connection.class);
        }

        /** Gives a connection. Needs a key that can read. */
        public Answer<Connection> get(String landscape, String connection, ConnectionsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections/{connection}", null), new String[] {landscape, connection}, query, null, options, Connection.class);
        }

        /** Lists connections by name. Needs a key that can read. */
        public Answer<ConnectionPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections", null), new String[] {landscape}, null, null, Options.NONE, ConnectionPage.class);
        }

        /** Lists connections by name. Needs a key that can read. */
        public Answer<ConnectionPage> list(String landscape, ConnectionsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections", null), new String[] {landscape}, query, null, Options.NONE, ConnectionPage.class);
        }

        /** Lists connections by name. Needs a key that can read. */
        public Answer<ConnectionPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections", null), new String[] {landscape}, null, null, options, ConnectionPage.class);
        }

        /** Lists connections by name. Needs a key that can read. */
        public Answer<ConnectionPage> list(String landscape, ConnectionsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections", null), new String[] {landscape}, query, null, options, ConnectionPage.class);
        }

        /** Lists connections by name. Needs a key that can read. */
        public Iterable<Connection> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/connections", null), new String[] {landscape}, null, Options.NONE, Connection.class);
        }

        /** Lists connections by name. Needs a key that can read. */
        public Iterable<Connection> all(String landscape, ConnectionsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/connections", null), new String[] {landscape}, query, Options.NONE, Connection.class);
        }

        /** Has an AI suggest a description. The model stays as it is. Needs a key that can write. */
        public Answer<SuggestedDescription> suggest(String landscape, String connection, SuggestDescription body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/connections/{connection}/suggest-description", "application/json"), new String[] {landscape, connection}, null, body, Options.NONE, SuggestedDescription.class);
        }

        /** Has an AI suggest a description. The model stays as it is. Needs a key that can write. */
        public Answer<SuggestedDescription> suggest(String landscape, String connection, SuggestDescription body, ConnectionsSuggestQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/connections/{connection}/suggest-description", "application/json"), new String[] {landscape, connection}, query, body, Options.NONE, SuggestedDescription.class);
        }

        /** Has an AI suggest a description. The model stays as it is. Needs a key that can write. */
        public Answer<SuggestedDescription> suggest(String landscape, String connection, SuggestDescription body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/connections/{connection}/suggest-description", "application/json"), new String[] {landscape, connection}, null, body, options, SuggestedDescription.class);
        }

        /** Has an AI suggest a description. The model stays as it is. Needs a key that can write. */
        public Answer<SuggestedDescription> suggest(String landscape, String connection, SuggestDescription body, ConnectionsSuggestQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/connections/{connection}/suggest-description", "application/json"), new String[] {landscape, connection}, query, body, options, SuggestedDescription.class);
        }

        /** Changes some fields of a connection, or what it connects. Needs a key that can write. */
        public Answer<Connection> update(String landscape, String connection, ConnectionFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/connections/{connection}", "application/json"), new String[] {landscape, connection}, null, body, Options.NONE, Connection.class);
        }

        /** Changes some fields of a connection, or what it connects. Needs a key that can write. */
        public Answer<Connection> update(String landscape, String connection, ConnectionFields body, ConnectionsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/connections/{connection}", "application/json"), new String[] {landscape, connection}, query, body, Options.NONE, Connection.class);
        }

        /** Changes some fields of a connection, or what it connects. Needs a key that can write. */
        public Answer<Connection> update(String landscape, String connection, ConnectionFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/connections/{connection}", "application/json"), new String[] {landscape, connection}, null, body, options, Connection.class);
        }

        /** Changes some fields of a connection, or what it connects. Needs a key that can write. */
        public Answer<Connection> update(String landscape, String connection, ConnectionFields body, ConnectionsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/connections/{connection}", "application/json"), new String[] {landscape, connection}, query, body, options, Connection.class);
        }
    }

    public final class ContractsApi {

        /** Says what differs from how a contract was in a version, or from another text, and what of it breaks others. Nothing is changed. Needs a key that can read. */
        public Answer<Compared> compare(String landscape, String contract, Against body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/contracts/{contract}/compare", "application/json"), new String[] {landscape, contract}, null, body, Options.NONE, Compared.class);
        }

        /** Says what differs from how a contract was in a version, or from another text, and what of it breaks others. Nothing is changed. Needs a key that can read. */
        public Answer<Compared> compare(String landscape, String contract, Against body, ContractsCompareQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/contracts/{contract}/compare", "application/json"), new String[] {landscape, contract}, query, body, Options.NONE, Compared.class);
        }

        /** Says what differs from how a contract was in a version, or from another text, and what of it breaks others. Nothing is changed. Needs a key that can read. */
        public Answer<Compared> compare(String landscape, String contract, Against body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/contracts/{contract}/compare", "application/json"), new String[] {landscape, contract}, null, body, options, Compared.class);
        }

        /** Says what differs from how a contract was in a version, or from another text, and what of it breaks others. Nothing is changed. Needs a key that can read. */
        public Answer<Compared> compare(String landscape, String contract, Against body, ContractsCompareQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/contracts/{contract}/compare", "application/json"), new String[] {landscape, contract}, query, body, options, Compared.class);
        }

        /** Gives what's in a contract: its operations with what they take and give, and its types. Needs a key that can read. */
        public Answer<Contents> contents(String landscape, String contract) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/contracts/{contract}/contents", null), new String[] {landscape, contract}, null, null, Options.NONE, Contents.class);
        }

        /** Gives what's in a contract: its operations with what they take and give, and its types. Needs a key that can read. */
        public Answer<Contents> contents(String landscape, String contract, ContractsContentsQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/contracts/{contract}/contents", null), new String[] {landscape, contract}, query, null, Options.NONE, Contents.class);
        }

        /** Gives what's in a contract: its operations with what they take and give, and its types. Needs a key that can read. */
        public Answer<Contents> contents(String landscape, String contract, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/contracts/{contract}/contents", null), new String[] {landscape, contract}, null, null, options, Contents.class);
        }

        /** Gives what's in a contract: its operations with what they take and give, and its types. Needs a key that can read. */
        public Answer<Contents> contents(String landscape, String contract, ContractsContentsQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/contracts/{contract}/contents", null), new String[] {landscape, contract}, query, null, options, Contents.class);
        }

        /** Adds a contract. Needs a key that can write. */
        public Answer<Contract> create(String landscape, NewContract body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/contracts", "application/json"), new String[] {landscape}, null, body, Options.NONE, Contract.class);
        }

        /** Adds a contract. Needs a key that can write. */
        public Answer<Contract> create(String landscape, NewContract body, ContractsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/contracts", "application/json"), new String[] {landscape}, query, body, Options.NONE, Contract.class);
        }

        /** Adds a contract. Needs a key that can write. */
        public Answer<Contract> create(String landscape, NewContract body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/contracts", "application/json"), new String[] {landscape}, null, body, options, Contract.class);
        }

        /** Adds a contract. Needs a key that can write. */
        public Answer<Contract> create(String landscape, NewContract body, ContractsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/contracts", "application/json"), new String[] {landscape}, query, body, options, Contract.class);
        }

        /** Deletes a contract. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String contract) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/contracts/{contract}", null), new String[] {landscape, contract}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a contract. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String contract, ContractsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/contracts/{contract}", null), new String[] {landscape, contract}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a contract. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String contract, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/contracts/{contract}", null), new String[] {landscape, contract}, null, null, options, Void.class);
        }

        /** Deletes a contract. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String contract, ContractsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/contracts/{contract}", null), new String[] {landscape, contract}, query, null, options, Void.class);
        }

        /** Gives a contract with its text. Needs a key that can read. */
        public Answer<Contract> get(String landscape, String contract) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/contracts/{contract}", null), new String[] {landscape, contract}, null, null, Options.NONE, Contract.class);
        }

        /** Gives a contract with its text. Needs a key that can read. */
        public Answer<Contract> get(String landscape, String contract, ContractsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/contracts/{contract}", null), new String[] {landscape, contract}, query, null, Options.NONE, Contract.class);
        }

        /** Gives a contract with its text. Needs a key that can read. */
        public Answer<Contract> get(String landscape, String contract, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/contracts/{contract}", null), new String[] {landscape, contract}, null, null, options, Contract.class);
        }

        /** Gives a contract with its text. Needs a key that can read. */
        public Answer<Contract> get(String landscape, String contract, ContractsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/contracts/{contract}", null), new String[] {landscape, contract}, query, null, options, Contract.class);
        }

        /** Lists the contracts of interfaces by name, without their texts. Needs a key that can read. */
        public Answer<ContractRowPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/contracts", null), new String[] {landscape}, null, null, Options.NONE, ContractRowPage.class);
        }

        /** Lists the contracts of interfaces by name, without their texts. Needs a key that can read. */
        public Answer<ContractRowPage> list(String landscape, ContractsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/contracts", null), new String[] {landscape}, query, null, Options.NONE, ContractRowPage.class);
        }

        /** Lists the contracts of interfaces by name, without their texts. Needs a key that can read. */
        public Answer<ContractRowPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/contracts", null), new String[] {landscape}, null, null, options, ContractRowPage.class);
        }

        /** Lists the contracts of interfaces by name, without their texts. Needs a key that can read. */
        public Answer<ContractRowPage> list(String landscape, ContractsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/contracts", null), new String[] {landscape}, query, null, options, ContractRowPage.class);
        }

        /** Lists the contracts of interfaces by name, without their texts. Needs a key that can read. */
        public Iterable<ContractRow> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/contracts", null), new String[] {landscape}, null, Options.NONE, ContractRow.class);
        }

        /** Lists the contracts of interfaces by name, without their texts. Needs a key that can read. */
        public Iterable<ContractRow> all(String landscape, ContractsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/contracts", null), new String[] {landscape}, query, Options.NONE, ContractRow.class);
        }

        /** Changes some fields of a contract. Needs a key that can write. */
        public Answer<Contract> update(String landscape, String contract, ContractFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/contracts/{contract}", "application/json"), new String[] {landscape, contract}, null, body, Options.NONE, Contract.class);
        }

        /** Changes some fields of a contract. Needs a key that can write. */
        public Answer<Contract> update(String landscape, String contract, ContractFields body, ContractsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/contracts/{contract}", "application/json"), new String[] {landscape, contract}, query, body, Options.NONE, Contract.class);
        }

        /** Changes some fields of a contract. Needs a key that can write. */
        public Answer<Contract> update(String landscape, String contract, ContractFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/contracts/{contract}", "application/json"), new String[] {landscape, contract}, null, body, options, Contract.class);
        }

        /** Changes some fields of a contract. Needs a key that can write. */
        public Answer<Contract> update(String landscape, String contract, ContractFields body, ContractsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/contracts/{contract}", "application/json"), new String[] {landscape, contract}, query, body, options, Contract.class);
        }
    }

    public final class DashboardsApi {

        /** Deletes a dashboard with what was asked for it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String dashboard) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/dashboards/{dashboard}", null), new String[] {landscape, dashboard}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a dashboard with what was asked for it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String dashboard, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/dashboards/{dashboard}", null), new String[] {landscape, dashboard}, null, null, options, Void.class);
        }

        /** Lists the dashboards with their tiles. Needs a key that can read. */
        public Answer<DashboardPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/dashboards", null), new String[] {landscape}, null, null, Options.NONE, DashboardPage.class);
        }

        /** Lists the dashboards with their tiles. Needs a key that can read. */
        public Answer<DashboardPage> list(String landscape, DashboardsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/dashboards", null), new String[] {landscape}, query, null, Options.NONE, DashboardPage.class);
        }

        /** Lists the dashboards with their tiles. Needs a key that can read. */
        public Answer<DashboardPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/dashboards", null), new String[] {landscape}, null, null, options, DashboardPage.class);
        }

        /** Lists the dashboards with their tiles. Needs a key that can read. */
        public Answer<DashboardPage> list(String landscape, DashboardsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/dashboards", null), new String[] {landscape}, query, null, options, DashboardPage.class);
        }

        /** Lists the dashboards with their tiles. Needs a key that can read. */
        public Iterable<Dashboard> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/dashboards", null), new String[] {landscape}, null, Options.NONE, Dashboard.class);
        }

        /** Lists the dashboards with their tiles. Needs a key that can read. */
        public Iterable<Dashboard> all(String landscape, DashboardsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/dashboards", null), new String[] {landscape}, query, Options.NONE, Dashboard.class);
        }

        /** Adds a dashboard, or changes it. Only people let a server ask other programs, so tiles that do can only stay as they are. Needs a key that can write. */
        public Answer<Dashboard> put(String landscape, String dashboard, DashboardFields body) {
            return Api.this.one(new Operation("PUT", "/landscapes/{landscape}/dashboards/{dashboard}", "application/json"), new String[] {landscape, dashboard}, null, body, Options.NONE, Dashboard.class);
        }

        /** Adds a dashboard, or changes it. Only people let a server ask other programs, so tiles that do can only stay as they are. Needs a key that can write. */
        public Answer<Dashboard> put(String landscape, String dashboard, DashboardFields body, Options options) {
            return Api.this.one(new Operation("PUT", "/landscapes/{landscape}/dashboards/{dashboard}", "application/json"), new String[] {landscape, dashboard}, null, body, options, Dashboard.class);
        }

        /** Gives what each tile of a dashboard shows now. Needs a key that can read. */
        public Answer<List<TileValue>> values(String landscape, String dashboard) {
            return Api.this.many(new Operation("GET", "/landscapes/{landscape}/dashboards/{dashboard}/values", null), new String[] {landscape, dashboard}, null, null, Options.NONE, TileValue.class);
        }

        /** Gives what each tile of a dashboard shows now. Needs a key that can read. */
        public Answer<List<TileValue>> values(String landscape, String dashboard, Options options) {
            return Api.this.many(new Operation("GET", "/landscapes/{landscape}/dashboards/{dashboard}/values", null), new String[] {landscape, dashboard}, null, null, options, TileValue.class);
        }
    }

    public final class DecisionsApi {

        /** Adds a decision, as a draft. Needs a key that can write. */
        public Answer<Decision> create(String landscape, NewDecision body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/decisions", "application/json"), new String[] {landscape}, null, body, Options.NONE, Decision.class);
        }

        /** Adds a decision, as a draft. Needs a key that can write. */
        public Answer<Decision> create(String landscape, NewDecision body, DecisionsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/decisions", "application/json"), new String[] {landscape}, query, body, Options.NONE, Decision.class);
        }

        /** Adds a decision, as a draft. Needs a key that can write. */
        public Answer<Decision> create(String landscape, NewDecision body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/decisions", "application/json"), new String[] {landscape}, null, body, options, Decision.class);
        }

        /** Adds a decision, as a draft. Needs a key that can write. */
        public Answer<Decision> create(String landscape, NewDecision body, DecisionsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/decisions", "application/json"), new String[] {landscape}, query, body, options, Decision.class);
        }

        /** Deletes a decision that wasn't accepted. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String decision) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/decisions/{decision}", null), new String[] {landscape, decision}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a decision that wasn't accepted. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String decision, DecisionsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/decisions/{decision}", null), new String[] {landscape, decision}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a decision that wasn't accepted. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String decision, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/decisions/{decision}", null), new String[] {landscape, decision}, null, null, options, Void.class);
        }

        /** Deletes a decision that wasn't accepted. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String decision, DecisionsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/decisions/{decision}", null), new String[] {landscape, decision}, query, null, options, Void.class);
        }

        /** Gives a decision. Needs a key that can read. */
        public Answer<Decision> get(String landscape, String decision) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/decisions/{decision}", null), new String[] {landscape, decision}, null, null, Options.NONE, Decision.class);
        }

        /** Gives a decision. Needs a key that can read. */
        public Answer<Decision> get(String landscape, String decision, DecisionsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/decisions/{decision}", null), new String[] {landscape, decision}, query, null, Options.NONE, Decision.class);
        }

        /** Gives a decision. Needs a key that can read. */
        public Answer<Decision> get(String landscape, String decision, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/decisions/{decision}", null), new String[] {landscape, decision}, null, null, options, Decision.class);
        }

        /** Gives a decision. Needs a key that can read. */
        public Answer<Decision> get(String landscape, String decision, DecisionsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/decisions/{decision}", null), new String[] {landscape, decision}, query, null, options, Decision.class);
        }

        /** Lists decisions by number. Needs a key that can read. */
        public Answer<DecisionPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/decisions", null), new String[] {landscape}, null, null, Options.NONE, DecisionPage.class);
        }

        /** Lists decisions by number. Needs a key that can read. */
        public Answer<DecisionPage> list(String landscape, DecisionsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/decisions", null), new String[] {landscape}, query, null, Options.NONE, DecisionPage.class);
        }

        /** Lists decisions by number. Needs a key that can read. */
        public Answer<DecisionPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/decisions", null), new String[] {landscape}, null, null, options, DecisionPage.class);
        }

        /** Lists decisions by number. Needs a key that can read. */
        public Answer<DecisionPage> list(String landscape, DecisionsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/decisions", null), new String[] {landscape}, query, null, options, DecisionPage.class);
        }

        /** Lists decisions by number. Needs a key that can read. */
        public Iterable<Decision> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/decisions", null), new String[] {landscape}, null, Options.NONE, Decision.class);
        }

        /** Lists decisions by number. Needs a key that can read. */
        public Iterable<Decision> all(String landscape, DecisionsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/decisions", null), new String[] {landscape}, query, Options.NONE, Decision.class);
        }

        /** Changes some fields of a decision, or accepts, rejects or supersedes it. Needs a key that can write. */
        public Answer<Decision> update(String landscape, String decision, DecisionFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/decisions/{decision}", "application/json"), new String[] {landscape, decision}, null, body, Options.NONE, Decision.class);
        }

        /** Changes some fields of a decision, or accepts, rejects or supersedes it. Needs a key that can write. */
        public Answer<Decision> update(String landscape, String decision, DecisionFields body, DecisionsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/decisions/{decision}", "application/json"), new String[] {landscape, decision}, query, body, Options.NONE, Decision.class);
        }

        /** Changes some fields of a decision, or accepts, rejects or supersedes it. Needs a key that can write. */
        public Answer<Decision> update(String landscape, String decision, DecisionFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/decisions/{decision}", "application/json"), new String[] {landscape, decision}, null, body, options, Decision.class);
        }

        /** Changes some fields of a decision, or accepts, rejects or supersedes it. Needs a key that can write. */
        public Answer<Decision> update(String landscape, String decision, DecisionFields body, DecisionsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/decisions/{decision}", "application/json"), new String[] {landscape, decision}, query, body, options, Decision.class);
        }
    }

    public final class DeliveryApi {

        /** Gives four numbers about how things are brought to an environment. Needs a key that can read. */
        public Answer<DeliveryNumbers> get(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/delivery", null), new String[] {landscape}, null, null, Options.NONE, DeliveryNumbers.class);
        }

        /** Gives four numbers about how things are brought to an environment. Needs a key that can read. */
        public Answer<DeliveryNumbers> get(String landscape, DeliveryGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/delivery", null), new String[] {landscape}, query, null, Options.NONE, DeliveryNumbers.class);
        }

        /** Gives four numbers about how things are brought to an environment. Needs a key that can read. */
        public Answer<DeliveryNumbers> get(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/delivery", null), new String[] {landscape}, null, null, options, DeliveryNumbers.class);
        }

        /** Gives four numbers about how things are brought to an environment. Needs a key that can read. */
        public Answer<DeliveryNumbers> get(String landscape, DeliveryGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/delivery", null), new String[] {landscape}, query, null, options, DeliveryNumbers.class);
        }
    }

    public final class DeploymentsApi {

        /** Lists what runs in which environment, and what's missing in one. Needs a key that can read. */
        public Answer<DeploymentPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/deployments", null), new String[] {landscape}, null, null, Options.NONE, DeploymentPage.class);
        }

        /** Lists what runs in which environment, and what's missing in one. Needs a key that can read. */
        public Answer<DeploymentPage> list(String landscape, DeploymentsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/deployments", null), new String[] {landscape}, query, null, Options.NONE, DeploymentPage.class);
        }

        /** Lists what runs in which environment, and what's missing in one. Needs a key that can read. */
        public Answer<DeploymentPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/deployments", null), new String[] {landscape}, null, null, options, DeploymentPage.class);
        }

        /** Lists what runs in which environment, and what's missing in one. Needs a key that can read. */
        public Answer<DeploymentPage> list(String landscape, DeploymentsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/deployments", null), new String[] {landscape}, query, null, options, DeploymentPage.class);
        }

        /** Lists what runs in which environment, and what's missing in one. Needs a key that can read. */
        public Iterable<Deployment> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/deployments", null), new String[] {landscape}, null, Options.NONE, Deployment.class);
        }

        /** Lists what runs in which environment, and what's missing in one. Needs a key that can read. */
        public Iterable<Deployment> all(String landscape, DeploymentsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/deployments", null), new String[] {landscape}, query, Options.NONE, Deployment.class);
        }
    }

    public final class DiagramGroupsApi {

        /** Adds a group of diagrams. Needs a key that can write. */
        public Answer<DiagramGroup> create(String landscape, NewGroup body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/diagram-groups", "application/json"), new String[] {landscape}, null, body, Options.NONE, DiagramGroup.class);
        }

        /** Adds a group of diagrams. Needs a key that can write. */
        public Answer<DiagramGroup> create(String landscape, NewGroup body, DiagramGroupsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/diagram-groups", "application/json"), new String[] {landscape}, query, body, Options.NONE, DiagramGroup.class);
        }

        /** Adds a group of diagrams. Needs a key that can write. */
        public Answer<DiagramGroup> create(String landscape, NewGroup body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/diagram-groups", "application/json"), new String[] {landscape}, null, body, options, DiagramGroup.class);
        }

        /** Adds a group of diagrams. Needs a key that can write. */
        public Answer<DiagramGroup> create(String landscape, NewGroup body, DiagramGroupsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/diagram-groups", "application/json"), new String[] {landscape}, query, body, options, DiagramGroup.class);
        }

        /** Deletes a group. The diagrams in it stay. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String group) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/diagram-groups/{group}", null), new String[] {landscape, group}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a group. The diagrams in it stay. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String group, DiagramGroupsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/diagram-groups/{group}", null), new String[] {landscape, group}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a group. The diagrams in it stay. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String group, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/diagram-groups/{group}", null), new String[] {landscape, group}, null, null, options, Void.class);
        }

        /** Deletes a group. The diagrams in it stay. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String group, DiagramGroupsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/diagram-groups/{group}", null), new String[] {landscape, group}, query, null, options, Void.class);
        }

        /** Whether there's a group of diagrams. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String group) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-groups/{group}/exists", null), new String[] {landscape, group}, null, null, Options.NONE, Exists.class);
        }

        /** Whether there's a group of diagrams. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String group, DiagramGroupsExistsQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-groups/{group}/exists", null), new String[] {landscape, group}, query, null, Options.NONE, Exists.class);
        }

        /** Whether there's a group of diagrams. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String group, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-groups/{group}/exists", null), new String[] {landscape, group}, null, null, options, Exists.class);
        }

        /** Whether there's a group of diagrams. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String group, DiagramGroupsExistsQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-groups/{group}/exists", null), new String[] {landscape, group}, query, null, options, Exists.class);
        }

        /** Gives a group of diagrams. Needs a key that can read. */
        public Answer<DiagramGroup> get(String landscape, String group) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-groups/{group}", null), new String[] {landscape, group}, null, null, Options.NONE, DiagramGroup.class);
        }

        /** Gives a group of diagrams. Needs a key that can read. */
        public Answer<DiagramGroup> get(String landscape, String group, DiagramGroupsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-groups/{group}", null), new String[] {landscape, group}, query, null, Options.NONE, DiagramGroup.class);
        }

        /** Gives a group of diagrams. Needs a key that can read. */
        public Answer<DiagramGroup> get(String landscape, String group, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-groups/{group}", null), new String[] {landscape, group}, null, null, options, DiagramGroup.class);
        }

        /** Gives a group of diagrams. Needs a key that can read. */
        public Answer<DiagramGroup> get(String landscape, String group, DiagramGroupsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-groups/{group}", null), new String[] {landscape, group}, query, null, options, DiagramGroup.class);
        }

        /** Lists groups of diagrams by name. Needs a key that can read. */
        public Answer<DiagramGroupPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-groups", null), new String[] {landscape}, null, null, Options.NONE, DiagramGroupPage.class);
        }

        /** Lists groups of diagrams by name. Needs a key that can read. */
        public Answer<DiagramGroupPage> list(String landscape, DiagramGroupsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-groups", null), new String[] {landscape}, query, null, Options.NONE, DiagramGroupPage.class);
        }

        /** Lists groups of diagrams by name. Needs a key that can read. */
        public Answer<DiagramGroupPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-groups", null), new String[] {landscape}, null, null, options, DiagramGroupPage.class);
        }

        /** Lists groups of diagrams by name. Needs a key that can read. */
        public Answer<DiagramGroupPage> list(String landscape, DiagramGroupsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-groups", null), new String[] {landscape}, query, null, options, DiagramGroupPage.class);
        }

        /** Lists groups of diagrams by name. Needs a key that can read. */
        public Iterable<DiagramGroup> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/diagram-groups", null), new String[] {landscape}, null, Options.NONE, DiagramGroup.class);
        }

        /** Lists groups of diagrams by name. Needs a key that can read. */
        public Iterable<DiagramGroup> all(String landscape, DiagramGroupsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/diagram-groups", null), new String[] {landscape}, query, Options.NONE, DiagramGroup.class);
        }

        /** Changes some fields of a group of diagrams. Needs a key that can write. */
        public Answer<DiagramGroup> update(String landscape, String group, GroupFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/diagram-groups/{group}", "application/json"), new String[] {landscape, group}, null, body, Options.NONE, DiagramGroup.class);
        }

        /** Changes some fields of a group of diagrams. Needs a key that can write. */
        public Answer<DiagramGroup> update(String landscape, String group, GroupFields body, DiagramGroupsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/diagram-groups/{group}", "application/json"), new String[] {landscape, group}, query, body, Options.NONE, DiagramGroup.class);
        }

        /** Changes some fields of a group of diagrams. Needs a key that can write. */
        public Answer<DiagramGroup> update(String landscape, String group, GroupFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/diagram-groups/{group}", "application/json"), new String[] {landscape, group}, null, body, options, DiagramGroup.class);
        }

        /** Changes some fields of a group of diagrams. Needs a key that can write. */
        public Answer<DiagramGroup> update(String landscape, String group, GroupFields body, DiagramGroupsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/diagram-groups/{group}", "application/json"), new String[] {landscape, group}, query, body, options, DiagramGroup.class);
        }
    }

    public final class DiagramsApi {

        /** Gives all that's on a diagram. Needs a key that can read. */
        public Answer<Content> content(String landscape, String diagram) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/content", null), new String[] {landscape, diagram}, null, null, Options.NONE, Content.class);
        }

        /** Gives all that's on a diagram. Needs a key that can read. */
        public Answer<Content> content(String landscape, String diagram, DiagramsContentQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/content", null), new String[] {landscape, diagram}, query, null, Options.NONE, Content.class);
        }

        /** Gives all that's on a diagram. Needs a key that can read. */
        public Answer<Content> content(String landscape, String diagram, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/content", null), new String[] {landscape, diagram}, null, null, options, Content.class);
        }

        /** Gives all that's on a diagram. Needs a key that can read. */
        public Answer<Content> content(String landscape, String diagram, DiagramsContentQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/content", null), new String[] {landscape, diagram}, query, null, options, Content.class);
        }

        /** Adds a diagram, with objects on it if you like. Needs a key that can write. */
        public Answer<DiagramInfo> create(String landscape, NewDiagram body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/diagrams", "application/json"), new String[] {landscape}, null, body, Options.NONE, DiagramInfo.class);
        }

        /** Adds a diagram, with objects on it if you like. Needs a key that can write. */
        public Answer<DiagramInfo> create(String landscape, NewDiagram body, DiagramsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/diagrams", "application/json"), new String[] {landscape}, query, body, Options.NONE, DiagramInfo.class);
        }

        /** Adds a diagram, with objects on it if you like. Needs a key that can write. */
        public Answer<DiagramInfo> create(String landscape, NewDiagram body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/diagrams", "application/json"), new String[] {landscape}, null, body, options, DiagramInfo.class);
        }

        /** Adds a diagram, with objects on it if you like. Needs a key that can write. */
        public Answer<DiagramInfo> create(String landscape, NewDiagram body, DiagramsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/diagrams", "application/json"), new String[] {landscape}, query, body, options, DiagramInfo.class);
        }

        /** Deletes a diagram with its flows. What was on it stays in the model. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String diagram) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/diagrams/{diagram}", null), new String[] {landscape, diagram}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a diagram with its flows. What was on it stays in the model. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String diagram, DiagramsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/diagrams/{diagram}", null), new String[] {landscape, diagram}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a diagram with its flows. What was on it stays in the model. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String diagram, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/diagrams/{diagram}", null), new String[] {landscape, diagram}, null, null, options, Void.class);
        }

        /** Deletes a diagram with its flows. What was on it stays in the model. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String diagram, DiagramsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/diagrams/{diagram}", null), new String[] {landscape, diagram}, query, null, options, Void.class);
        }

        /** Changes what's on a diagram, piece by piece. Needs a key that can write. */
        public Answer<Content> edit(String landscape, String diagram, ContentFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/diagrams/{diagram}/content", "application/json"), new String[] {landscape, diagram}, null, body, Options.NONE, Content.class);
        }

        /** Changes what's on a diagram, piece by piece. Needs a key that can write. */
        public Answer<Content> edit(String landscape, String diagram, ContentFields body, DiagramsEditQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/diagrams/{diagram}/content", "application/json"), new String[] {landscape, diagram}, query, body, Options.NONE, Content.class);
        }

        /** Changes what's on a diagram, piece by piece. Needs a key that can write. */
        public Answer<Content> edit(String landscape, String diagram, ContentFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/diagrams/{diagram}/content", "application/json"), new String[] {landscape, diagram}, null, body, options, Content.class);
        }

        /** Changes what's on a diagram, piece by piece. Needs a key that can write. */
        public Answer<Content> edit(String landscape, String diagram, ContentFields body, DiagramsEditQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/diagrams/{diagram}/content", "application/json"), new String[] {landscape, diagram}, query, body, options, Content.class);
        }

        /** Whether there's a diagram. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String diagram) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/exists", null), new String[] {landscape, diagram}, null, null, Options.NONE, Exists.class);
        }

        /** Whether there's a diagram. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String diagram, DiagramsExistsQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/exists", null), new String[] {landscape, diagram}, query, null, Options.NONE, Exists.class);
        }

        /** Whether there's a diagram. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String diagram, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/exists", null), new String[] {landscape, diagram}, null, null, options, Exists.class);
        }

        /** Whether there's a diagram. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String diagram, DiagramsExistsQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/exists", null), new String[] {landscape, diagram}, query, null, options, Exists.class);
        }

        /** Puts all on a diagram that belongs there and isn't on it yet, with the connections. Needs a key that can write. */
        public Answer<Content> fill(String landscape, String diagram) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/diagrams/{diagram}/fill", null), new String[] {landscape, diagram}, null, null, Options.NONE, Content.class);
        }

        /** Puts all on a diagram that belongs there and isn't on it yet, with the connections. Needs a key that can write. */
        public Answer<Content> fill(String landscape, String diagram, DiagramsFillQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/diagrams/{diagram}/fill", null), new String[] {landscape, diagram}, query, null, Options.NONE, Content.class);
        }

        /** Puts all on a diagram that belongs there and isn't on it yet, with the connections. Needs a key that can write. */
        public Answer<Content> fill(String landscape, String diagram, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/diagrams/{diagram}/fill", null), new String[] {landscape, diagram}, null, null, options, Content.class);
        }

        /** Puts all on a diagram that belongs there and isn't on it yet, with the connections. Needs a key that can write. */
        public Answer<Content> fill(String landscape, String diagram, DiagramsFillQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/diagrams/{diagram}/fill", null), new String[] {landscape, diagram}, query, null, options, Content.class);
        }

        /** Gives a diagram, without what's on it. Needs a key that can read. */
        public Answer<DiagramInfo> get(String landscape, String diagram) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}", null), new String[] {landscape, diagram}, null, null, Options.NONE, DiagramInfo.class);
        }

        /** Gives a diagram, without what's on it. Needs a key that can read. */
        public Answer<DiagramInfo> get(String landscape, String diagram, DiagramsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}", null), new String[] {landscape, diagram}, query, null, Options.NONE, DiagramInfo.class);
        }

        /** Gives a diagram, without what's on it. Needs a key that can read. */
        public Answer<DiagramInfo> get(String landscape, String diagram, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}", null), new String[] {landscape, diagram}, null, null, options, DiagramInfo.class);
        }

        /** Gives a diagram, without what's on it. Needs a key that can read. */
        public Answer<DiagramInfo> get(String landscape, String diagram, DiagramsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}", null), new String[] {landscape, diagram}, query, null, options, DiagramInfo.class);
        }

        /** Lists diagrams by name, or by group. Needs a key that can read. */
        public Answer<DiagramInfoPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams", null), new String[] {landscape}, null, null, Options.NONE, DiagramInfoPage.class);
        }

        /** Lists diagrams by name, or by group. Needs a key that can read. */
        public Answer<DiagramInfoPage> list(String landscape, DiagramsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams", null), new String[] {landscape}, query, null, Options.NONE, DiagramInfoPage.class);
        }

        /** Lists diagrams by name, or by group. Needs a key that can read. */
        public Answer<DiagramInfoPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams", null), new String[] {landscape}, null, null, options, DiagramInfoPage.class);
        }

        /** Lists diagrams by name, or by group. Needs a key that can read. */
        public Answer<DiagramInfoPage> list(String landscape, DiagramsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams", null), new String[] {landscape}, query, null, options, DiagramInfoPage.class);
        }

        /** Lists diagrams by name, or by group. Needs a key that can read. */
        public Iterable<DiagramInfo> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/diagrams", null), new String[] {landscape}, null, Options.NONE, DiagramInfo.class);
        }

        /** Lists diagrams by name, or by group. Needs a key that can read. */
        public Iterable<DiagramInfo> all(String landscape, DiagramsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/diagrams", null), new String[] {landscape}, query, Options.NONE, DiagramInfo.class);
        }

        /** Gives a diagram as a C4 diagram for Mermaid. Needs a key that can read. */
        public Answer<byte[]> mermaid(String landscape, String diagram) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/mermaid", null), new String[] {landscape, diagram}, null, null, Options.NONE, byte[].class);
        }

        /** Gives a diagram as a C4 diagram for Mermaid. Needs a key that can read. */
        public Answer<byte[]> mermaid(String landscape, String diagram, DiagramsMermaidQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/mermaid", null), new String[] {landscape, diagram}, query, null, Options.NONE, byte[].class);
        }

        /** Gives a diagram as a C4 diagram for Mermaid. Needs a key that can read. */
        public Answer<byte[]> mermaid(String landscape, String diagram, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/mermaid", null), new String[] {landscape, diagram}, null, null, options, byte[].class);
        }

        /** Gives a diagram as a C4 diagram for Mermaid. Needs a key that can read. */
        public Answer<byte[]> mermaid(String landscape, String diagram, DiagramsMermaidQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/mermaid", null), new String[] {landscape, diagram}, query, null, options, byte[].class);
        }

        /** Gives a small picture of a diagram. Needs a key that can read. */
        public Answer<byte[]> thumbnail(String landscape, String diagram) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/thumbnail", null), new String[] {landscape, diagram}, null, null, Options.NONE, byte[].class);
        }

        /** Gives a small picture of a diagram. Needs a key that can read. */
        public Answer<byte[]> thumbnail(String landscape, String diagram, DiagramsThumbnailQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/thumbnail", null), new String[] {landscape, diagram}, query, null, Options.NONE, byte[].class);
        }

        /** Gives a small picture of a diagram. Needs a key that can read. */
        public Answer<byte[]> thumbnail(String landscape, String diagram, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/thumbnail", null), new String[] {landscape, diagram}, null, null, options, byte[].class);
        }

        /** Gives a small picture of a diagram. Needs a key that can read. */
        public Answer<byte[]> thumbnail(String landscape, String diagram, DiagramsThumbnailQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagrams/{diagram}/thumbnail", null), new String[] {landscape, diagram}, query, null, options, byte[].class);
        }

        /** Says where the small pictures of diagrams are, and which of them changed. Needs a key that can read. */
        public Answer<ThumbnailPage> thumbnails(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-thumbnails", null), new String[] {landscape}, null, null, Options.NONE, ThumbnailPage.class);
        }

        /** Says where the small pictures of diagrams are, and which of them changed. Needs a key that can read. */
        public Answer<ThumbnailPage> thumbnails(String landscape, DiagramsThumbnailsQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-thumbnails", null), new String[] {landscape}, query, null, Options.NONE, ThumbnailPage.class);
        }

        /** Says where the small pictures of diagrams are, and which of them changed. Needs a key that can read. */
        public Answer<ThumbnailPage> thumbnails(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-thumbnails", null), new String[] {landscape}, null, null, options, ThumbnailPage.class);
        }

        /** Says where the small pictures of diagrams are, and which of them changed. Needs a key that can read. */
        public Answer<ThumbnailPage> thumbnails(String landscape, DiagramsThumbnailsQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/diagram-thumbnails", null), new String[] {landscape}, query, null, options, ThumbnailPage.class);
        }

        /** Says where the small pictures of diagrams are, and which of them changed. Needs a key that can read. */
        public Iterable<Thumbnail> thumbnailsAll(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/diagram-thumbnails", null), new String[] {landscape}, null, Options.NONE, Thumbnail.class);
        }

        /** Says where the small pictures of diagrams are, and which of them changed. Needs a key that can read. */
        public Iterable<Thumbnail> thumbnailsAll(String landscape, DiagramsThumbnailsQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/diagram-thumbnails", null), new String[] {landscape}, query, Options.NONE, Thumbnail.class);
        }

        /** Changes some fields of a diagram, or what it looks into. Needs a key that can write. */
        public Answer<DiagramInfo> update(String landscape, String diagram, DiagramFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/diagrams/{diagram}", "application/json"), new String[] {landscape, diagram}, null, body, Options.NONE, DiagramInfo.class);
        }

        /** Changes some fields of a diagram, or what it looks into. Needs a key that can write. */
        public Answer<DiagramInfo> update(String landscape, String diagram, DiagramFields body, DiagramsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/diagrams/{diagram}", "application/json"), new String[] {landscape, diagram}, query, body, Options.NONE, DiagramInfo.class);
        }

        /** Changes some fields of a diagram, or what it looks into. Needs a key that can write. */
        public Answer<DiagramInfo> update(String landscape, String diagram, DiagramFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/diagrams/{diagram}", "application/json"), new String[] {landscape, diagram}, null, body, options, DiagramInfo.class);
        }

        /** Changes some fields of a diagram, or what it looks into. Needs a key that can write. */
        public Answer<DiagramInfo> update(String landscape, String diagram, DiagramFields body, DiagramsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/diagrams/{diagram}", "application/json"), new String[] {landscape, diagram}, query, body, options, DiagramInfo.class);
        }
    }

    public final class DocumentsApi {

        /** Attaches a file of up to 10 MB to a document. Needs a key that can write. */
        public Answer<Document> attach(String landscape, String document, byte[] body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/documents/{document}/attachments", "application/octet-stream"), new String[] {landscape, document}, null, body, Options.NONE, Document.class);
        }

        /** Attaches a file of up to 10 MB to a document. Needs a key that can write. */
        public Answer<Document> attach(String landscape, String document, byte[] body, DocumentsAttachQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/documents/{document}/attachments", "application/octet-stream"), new String[] {landscape, document}, query, body, Options.NONE, Document.class);
        }

        /** Attaches a file of up to 10 MB to a document. Needs a key that can write. */
        public Answer<Document> attach(String landscape, String document, byte[] body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/documents/{document}/attachments", "application/octet-stream"), new String[] {landscape, document}, null, body, options, Document.class);
        }

        /** Attaches a file of up to 10 MB to a document. Needs a key that can write. */
        public Answer<Document> attach(String landscape, String document, byte[] body, DocumentsAttachQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/documents/{document}/attachments", "application/octet-stream"), new String[] {landscape, document}, query, body, options, Document.class);
        }

        /** Gives a file that's attached to a document, to be saved. Needs a key that can read. */
        public Answer<byte[]> attachment(String landscape, String document, String attachment) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/documents/{document}/attachments/{attachment}", null), new String[] {landscape, document, attachment}, null, null, Options.NONE, byte[].class);
        }

        /** Gives a file that's attached to a document, to be saved. Needs a key that can read. */
        public Answer<byte[]> attachment(String landscape, String document, String attachment, DocumentsAttachmentQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/documents/{document}/attachments/{attachment}", null), new String[] {landscape, document, attachment}, query, null, Options.NONE, byte[].class);
        }

        /** Gives a file that's attached to a document, to be saved. Needs a key that can read. */
        public Answer<byte[]> attachment(String landscape, String document, String attachment, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/documents/{document}/attachments/{attachment}", null), new String[] {landscape, document, attachment}, null, null, options, byte[].class);
        }

        /** Gives a file that's attached to a document, to be saved. Needs a key that can read. */
        public Answer<byte[]> attachment(String landscape, String document, String attachment, DocumentsAttachmentQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/documents/{document}/attachments/{attachment}", null), new String[] {landscape, document, attachment}, query, null, options, byte[].class);
        }

        /** Adds a document. Needs a key that can write. */
        public Answer<Document> create(String landscape, NewDocument body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/documents", "application/json"), new String[] {landscape}, null, body, Options.NONE, Document.class);
        }

        /** Adds a document. Needs a key that can write. */
        public Answer<Document> create(String landscape, NewDocument body, DocumentsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/documents", "application/json"), new String[] {landscape}, query, body, Options.NONE, Document.class);
        }

        /** Adds a document. Needs a key that can write. */
        public Answer<Document> create(String landscape, NewDocument body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/documents", "application/json"), new String[] {landscape}, null, body, options, Document.class);
        }

        /** Adds a document. Needs a key that can write. */
        public Answer<Document> create(String landscape, NewDocument body, DocumentsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/documents", "application/json"), new String[] {landscape}, query, body, options, Document.class);
        }

        /** Deletes a document. Versions still have it, with its files. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String document) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/documents/{document}", null), new String[] {landscape, document}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a document. Versions still have it, with its files. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String document, DocumentsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/documents/{document}", null), new String[] {landscape, document}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a document. Versions still have it, with its files. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String document, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/documents/{document}", null), new String[] {landscape, document}, null, null, options, Void.class);
        }

        /** Deletes a document. Versions still have it, with its files. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String document, DocumentsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/documents/{document}", null), new String[] {landscape, document}, query, null, options, Void.class);
        }

        /** Takes a file off a document. Needs a key that can write. */
        public Answer<Void> detach(String landscape, String document, String attachment) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/documents/{document}/attachments/{attachment}", null), new String[] {landscape, document, attachment}, null, null, Options.NONE, Void.class);
        }

        /** Takes a file off a document. Needs a key that can write. */
        public Answer<Void> detach(String landscape, String document, String attachment, DocumentsDetachQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/documents/{document}/attachments/{attachment}", null), new String[] {landscape, document, attachment}, query, null, Options.NONE, Void.class);
        }

        /** Takes a file off a document. Needs a key that can write. */
        public Answer<Void> detach(String landscape, String document, String attachment, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/documents/{document}/attachments/{attachment}", null), new String[] {landscape, document, attachment}, null, null, options, Void.class);
        }

        /** Takes a file off a document. Needs a key that can write. */
        public Answer<Void> detach(String landscape, String document, String attachment, DocumentsDetachQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/documents/{document}/attachments/{attachment}", null), new String[] {landscape, document, attachment}, query, null, options, Void.class);
        }

        /** Gives a document with its text. Needs a key that can read. */
        public Answer<Document> get(String landscape, String document) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/documents/{document}", null), new String[] {landscape, document}, null, null, Options.NONE, Document.class);
        }

        /** Gives a document with its text. Needs a key that can read. */
        public Answer<Document> get(String landscape, String document, DocumentsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/documents/{document}", null), new String[] {landscape, document}, query, null, Options.NONE, Document.class);
        }

        /** Gives a document with its text. Needs a key that can read. */
        public Answer<Document> get(String landscape, String document, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/documents/{document}", null), new String[] {landscape, document}, null, null, options, Document.class);
        }

        /** Gives a document with its text. Needs a key that can read. */
        public Answer<Document> get(String landscape, String document, DocumentsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/documents/{document}", null), new String[] {landscape, document}, query, null, options, Document.class);
        }

        /** Lists documents by title, without their texts. Needs a key that can read. */
        public Answer<DocumentRowPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/documents", null), new String[] {landscape}, null, null, Options.NONE, DocumentRowPage.class);
        }

        /** Lists documents by title, without their texts. Needs a key that can read. */
        public Answer<DocumentRowPage> list(String landscape, DocumentsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/documents", null), new String[] {landscape}, query, null, Options.NONE, DocumentRowPage.class);
        }

        /** Lists documents by title, without their texts. Needs a key that can read. */
        public Answer<DocumentRowPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/documents", null), new String[] {landscape}, null, null, options, DocumentRowPage.class);
        }

        /** Lists documents by title, without their texts. Needs a key that can read. */
        public Answer<DocumentRowPage> list(String landscape, DocumentsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/documents", null), new String[] {landscape}, query, null, options, DocumentRowPage.class);
        }

        /** Lists documents by title, without their texts. Needs a key that can read. */
        public Iterable<DocumentRow> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/documents", null), new String[] {landscape}, null, Options.NONE, DocumentRow.class);
        }

        /** Lists documents by title, without their texts. Needs a key that can read. */
        public Iterable<DocumentRow> all(String landscape, DocumentsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/documents", null), new String[] {landscape}, query, Options.NONE, DocumentRow.class);
        }

        /** Changes some fields of a document. Needs a key that can write. */
        public Answer<Document> update(String landscape, String document, DocumentFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/documents/{document}", "application/json"), new String[] {landscape, document}, null, body, Options.NONE, Document.class);
        }

        /** Changes some fields of a document. Needs a key that can write. */
        public Answer<Document> update(String landscape, String document, DocumentFields body, DocumentsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/documents/{document}", "application/json"), new String[] {landscape, document}, query, body, Options.NONE, Document.class);
        }

        /** Changes some fields of a document. Needs a key that can write. */
        public Answer<Document> update(String landscape, String document, DocumentFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/documents/{document}", "application/json"), new String[] {landscape, document}, null, body, options, Document.class);
        }

        /** Changes some fields of a document. Needs a key that can write. */
        public Answer<Document> update(String landscape, String document, DocumentFields body, DocumentsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/documents/{document}", "application/json"), new String[] {landscape, document}, query, body, options, Document.class);
        }
    }

    public final class DomainsApi {

        /** Adds a domain. Needs a key that can write. */
        public Answer<Domain> create(String landscape, NewDomain body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/domains", "application/json"), new String[] {landscape}, null, body, Options.NONE, Domain.class);
        }

        /** Adds a domain. Needs a key that can write. */
        public Answer<Domain> create(String landscape, NewDomain body, DomainsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/domains", "application/json"), new String[] {landscape}, query, body, Options.NONE, Domain.class);
        }

        /** Adds a domain. Needs a key that can write. */
        public Answer<Domain> create(String landscape, NewDomain body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/domains", "application/json"), new String[] {landscape}, null, body, options, Domain.class);
        }

        /** Adds a domain. Needs a key that can write. */
        public Answer<Domain> create(String landscape, NewDomain body, DomainsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/domains", "application/json"), new String[] {landscape}, query, body, options, Domain.class);
        }

        /** Deletes a domain with all that's in it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String domain) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a domain with all that's in it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String domain, DomainsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a domain with all that's in it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String domain, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, null, null, options, Void.class);
        }

        /** Deletes a domain with all that's in it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String domain, DomainsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, query, null, options, Void.class);
        }

        /** Whether there's a domain. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String domain) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}/exists", null), new String[] {landscape, domain}, null, null, Options.NONE, Exists.class);
        }

        /** Whether there's a domain. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String domain, DomainsExistsQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}/exists", null), new String[] {landscape, domain}, query, null, Options.NONE, Exists.class);
        }

        /** Whether there's a domain. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String domain, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}/exists", null), new String[] {landscape, domain}, null, null, options, Exists.class);
        }

        /** Whether there's a domain. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String domain, DomainsExistsQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}/exists", null), new String[] {landscape, domain}, query, null, options, Exists.class);
        }

        /** Gives a domain. Needs a key that can read. */
        public Answer<Domain> get(String landscape, String domain) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, null, null, Options.NONE, Domain.class);
        }

        /** Gives a domain. Needs a key that can read. */
        public Answer<Domain> get(String landscape, String domain, DomainsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, query, null, Options.NONE, Domain.class);
        }

        /** Gives a domain. Needs a key that can read. */
        public Answer<Domain> get(String landscape, String domain, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, null, null, options, Domain.class);
        }

        /** Gives a domain. Needs a key that can read. */
        public Answer<Domain> get(String landscape, String domain, DomainsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, query, null, options, Domain.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Answer<DomainPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, null, null, Options.NONE, DomainPage.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Answer<DomainPage> list(String landscape, DomainsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, query, null, Options.NONE, DomainPage.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Answer<DomainPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, null, null, options, DomainPage.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Answer<DomainPage> list(String landscape, DomainsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, query, null, options, DomainPage.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Iterable<Domain> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, null, Options.NONE, Domain.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Iterable<Domain> all(String landscape, DomainsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, query, Options.NONE, Domain.class);
        }

        /** Changes some fields of a domain. Needs a key that can write. */
        public Answer<Domain> update(String landscape, String domain, DomainFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/domains/{domain}", "application/json"), new String[] {landscape, domain}, null, body, Options.NONE, Domain.class);
        }

        /** Changes some fields of a domain. Needs a key that can write. */
        public Answer<Domain> update(String landscape, String domain, DomainFields body, DomainsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/domains/{domain}", "application/json"), new String[] {landscape, domain}, query, body, Options.NONE, Domain.class);
        }

        /** Changes some fields of a domain. Needs a key that can write. */
        public Answer<Domain> update(String landscape, String domain, DomainFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/domains/{domain}", "application/json"), new String[] {landscape, domain}, null, body, options, Domain.class);
        }

        /** Changes some fields of a domain. Needs a key that can write. */
        public Answer<Domain> update(String landscape, String domain, DomainFields body, DomainsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/domains/{domain}", "application/json"), new String[] {landscape, domain}, query, body, options, Domain.class);
        }
    }

    public final class DraftsApi {

        /** Starts a proposal from how things are now. Needs a key that can write. */
        public Answer<DraftInfo> create(String landscape, NewDraft body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/drafts", "application/json"), new String[] {landscape}, null, body, Options.NONE, DraftInfo.class);
        }

        /** Starts a proposal from how things are now. Needs a key that can write. */
        public Answer<DraftInfo> create(String landscape, NewDraft body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/drafts", "application/json"), new String[] {landscape}, null, body, options, DraftInfo.class);
        }

        /** Deletes a proposal. How things are now stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String draft) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/drafts/{draft}", null), new String[] {landscape, draft}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a proposal. How things are now stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String draft, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/drafts/{draft}", null), new String[] {landscape, draft}, null, null, options, Void.class);
        }

        /** Gives a proposal with what it changes, and what has to be decided to merge it. Needs a key that can read. */
        public Answer<DraftDetail> get(String landscape, String draft) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts/{draft}", null), new String[] {landscape, draft}, null, null, Options.NONE, DraftDetail.class);
        }

        /** Gives a proposal with what it changes, and what has to be decided to merge it. Needs a key that can read. */
        public Answer<DraftDetail> get(String landscape, String draft, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts/{draft}", null), new String[] {landscape, draft}, null, null, options, DraftDetail.class);
        }

        /** Lists proposals, the latest first. Needs a key that can read. */
        public Answer<DraftInfoPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts", null), new String[] {landscape}, null, null, Options.NONE, DraftInfoPage.class);
        }

        /** Lists proposals, the latest first. Needs a key that can read. */
        public Answer<DraftInfoPage> list(String landscape, DraftsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts", null), new String[] {landscape}, query, null, Options.NONE, DraftInfoPage.class);
        }

        /** Lists proposals, the latest first. Needs a key that can read. */
        public Answer<DraftInfoPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts", null), new String[] {landscape}, null, null, options, DraftInfoPage.class);
        }

        /** Lists proposals, the latest first. Needs a key that can read. */
        public Answer<DraftInfoPage> list(String landscape, DraftsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts", null), new String[] {landscape}, query, null, options, DraftInfoPage.class);
        }

        /** Lists proposals, the latest first. Needs a key that can read. */
        public Iterable<DraftInfo> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/drafts", null), new String[] {landscape}, null, Options.NONE, DraftInfo.class);
        }

        /** Lists proposals, the latest first. Needs a key that can read. */
        public Iterable<DraftInfo> all(String landscape, DraftsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/drafts", null), new String[] {landscape}, query, Options.NONE, DraftInfo.class);
        }

        /** Merges a proposal into how things are now, once, and keeps a version of that. Needs a key that can write. */
        public Answer<MergedDraft> merge(String landscape, String draft, DraftMerge body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/drafts/{draft}/merge", "application/json"), new String[] {landscape, draft}, null, body, Options.NONE, MergedDraft.class);
        }

        /** Merges a proposal into how things are now, once, and keeps a version of that. Needs a key that can write. */
        public Answer<MergedDraft> merge(String landscape, String draft, DraftMerge body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/drafts/{draft}/merge", "application/json"), new String[] {landscape, draft}, null, body, options, MergedDraft.class);
        }

        /** Changes what a proposal is called, or puts it aside. Needs a key that can write. */
        public Answer<DraftInfo> update(String landscape, String draft, DraftFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/drafts/{draft}", "application/json"), new String[] {landscape, draft}, null, body, Options.NONE, DraftInfo.class);
        }

        /** Changes what a proposal is called, or puts it aside. Needs a key that can write. */
        public Answer<DraftInfo> update(String landscape, String draft, DraftFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/drafts/{draft}", "application/json"), new String[] {landscape, draft}, null, body, options, DraftInfo.class);
        }
    }

    public final class EnvironmentsApi {

        /** Adds an environment, such as Live or Staging. Needs a key that can write. */
        public Answer<Environment> create(String landscape, NewEnvironment body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/environments", "application/json"), new String[] {landscape}, null, body, Options.NONE, Environment.class);
        }

        /** Adds an environment, such as Live or Staging. Needs a key that can write. */
        public Answer<Environment> create(String landscape, NewEnvironment body, EnvironmentsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/environments", "application/json"), new String[] {landscape}, query, body, Options.NONE, Environment.class);
        }

        /** Adds an environment, such as Live or Staging. Needs a key that can write. */
        public Answer<Environment> create(String landscape, NewEnvironment body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/environments", "application/json"), new String[] {landscape}, null, body, options, Environment.class);
        }

        /** Adds an environment, such as Live or Staging. Needs a key that can write. */
        public Answer<Environment> create(String landscape, NewEnvironment body, EnvironmentsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/environments", "application/json"), new String[] {landscape}, query, body, options, Environment.class);
        }

        /** Deletes an environment with its nodes, what runs on them and its diagrams. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String environment) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/environments/{environment}", null), new String[] {landscape, environment}, null, null, Options.NONE, Void.class);
        }

        /** Deletes an environment with its nodes, what runs on them and its diagrams. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String environment, EnvironmentsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/environments/{environment}", null), new String[] {landscape, environment}, query, null, Options.NONE, Void.class);
        }

        /** Deletes an environment with its nodes, what runs on them and its diagrams. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String environment, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/environments/{environment}", null), new String[] {landscape, environment}, null, null, options, Void.class);
        }

        /** Deletes an environment with its nodes, what runs on them and its diagrams. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String environment, EnvironmentsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/environments/{environment}", null), new String[] {landscape, environment}, query, null, options, Void.class);
        }

        /** Whether there's an environment. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String environment) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/environments/{environment}/exists", null), new String[] {landscape, environment}, null, null, Options.NONE, Exists.class);
        }

        /** Whether there's an environment. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String environment, EnvironmentsExistsQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/environments/{environment}/exists", null), new String[] {landscape, environment}, query, null, Options.NONE, Exists.class);
        }

        /** Whether there's an environment. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String environment, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/environments/{environment}/exists", null), new String[] {landscape, environment}, null, null, options, Exists.class);
        }

        /** Whether there's an environment. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String environment, EnvironmentsExistsQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/environments/{environment}/exists", null), new String[] {landscape, environment}, query, null, options, Exists.class);
        }

        /** Gives an environment. Needs a key that can read. */
        public Answer<Environment> get(String landscape, String environment) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/environments/{environment}", null), new String[] {landscape, environment}, null, null, Options.NONE, Environment.class);
        }

        /** Gives an environment. Needs a key that can read. */
        public Answer<Environment> get(String landscape, String environment, EnvironmentsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/environments/{environment}", null), new String[] {landscape, environment}, query, null, Options.NONE, Environment.class);
        }

        /** Gives an environment. Needs a key that can read. */
        public Answer<Environment> get(String landscape, String environment, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/environments/{environment}", null), new String[] {landscape, environment}, null, null, options, Environment.class);
        }

        /** Gives an environment. Needs a key that can read. */
        public Answer<Environment> get(String landscape, String environment, EnvironmentsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/environments/{environment}", null), new String[] {landscape, environment}, query, null, options, Environment.class);
        }

        /** Lists the environments that things run in, by name. Needs a key that can read. */
        public Answer<EnvironmentPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/environments", null), new String[] {landscape}, null, null, Options.NONE, EnvironmentPage.class);
        }

        /** Lists the environments that things run in, by name. Needs a key that can read. */
        public Answer<EnvironmentPage> list(String landscape, EnvironmentsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/environments", null), new String[] {landscape}, query, null, Options.NONE, EnvironmentPage.class);
        }

        /** Lists the environments that things run in, by name. Needs a key that can read. */
        public Answer<EnvironmentPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/environments", null), new String[] {landscape}, null, null, options, EnvironmentPage.class);
        }

        /** Lists the environments that things run in, by name. Needs a key that can read. */
        public Answer<EnvironmentPage> list(String landscape, EnvironmentsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/environments", null), new String[] {landscape}, query, null, options, EnvironmentPage.class);
        }

        /** Lists the environments that things run in, by name. Needs a key that can read. */
        public Iterable<Environment> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/environments", null), new String[] {landscape}, null, Options.NONE, Environment.class);
        }

        /** Lists the environments that things run in, by name. Needs a key that can read. */
        public Iterable<Environment> all(String landscape, EnvironmentsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/environments", null), new String[] {landscape}, query, Options.NONE, Environment.class);
        }

        /** Changes some fields of an environment. Needs a key that can write. */
        public Answer<Environment> update(String landscape, String environment, EnvironmentFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/environments/{environment}", "application/json"), new String[] {landscape, environment}, null, body, Options.NONE, Environment.class);
        }

        /** Changes some fields of an environment. Needs a key that can write. */
        public Answer<Environment> update(String landscape, String environment, EnvironmentFields body, EnvironmentsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/environments/{environment}", "application/json"), new String[] {landscape, environment}, query, body, Options.NONE, Environment.class);
        }

        /** Changes some fields of an environment. Needs a key that can write. */
        public Answer<Environment> update(String landscape, String environment, EnvironmentFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/environments/{environment}", "application/json"), new String[] {landscape, environment}, null, body, options, Environment.class);
        }

        /** Changes some fields of an environment. Needs a key that can write. */
        public Answer<Environment> update(String landscape, String environment, EnvironmentFields body, EnvironmentsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/environments/{environment}", "application/json"), new String[] {landscape, environment}, query, body, options, Environment.class);
        }
    }

    public final class ExportsApi {

        /** Begins to export a landscape, or a part of it, as a file. Needs a key that can read. */
        public Answer<Job> begin(String landscape, NewExport body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/exports", "application/json"), new String[] {landscape}, null, body, Options.NONE, Job.class);
        }

        /** Begins to export a landscape, or a part of it, as a file. Needs a key that can read. */
        public Answer<Job> begin(String landscape, NewExport body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/exports", "application/json"), new String[] {landscape}, null, body, options, Job.class);
        }
    }

    public final class FindingsApi {

        /** Lists what's worth a look in how a landscape is put together, the most severe first. Needs a key that can read. */
        public Answer<FindingPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/findings", null), new String[] {landscape}, null, null, Options.NONE, FindingPage.class);
        }

        /** Lists what's worth a look in how a landscape is put together, the most severe first. Needs a key that can read. */
        public Answer<FindingPage> list(String landscape, FindingsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/findings", null), new String[] {landscape}, query, null, Options.NONE, FindingPage.class);
        }

        /** Lists what's worth a look in how a landscape is put together, the most severe first. Needs a key that can read. */
        public Answer<FindingPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/findings", null), new String[] {landscape}, null, null, options, FindingPage.class);
        }

        /** Lists what's worth a look in how a landscape is put together, the most severe first. Needs a key that can read. */
        public Answer<FindingPage> list(String landscape, FindingsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/findings", null), new String[] {landscape}, query, null, options, FindingPage.class);
        }

        /** Lists what's worth a look in how a landscape is put together, the most severe first. Needs a key that can read. */
        public Iterable<Finding> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/findings", null), new String[] {landscape}, null, Options.NONE, Finding.class);
        }

        /** Lists what's worth a look in how a landscape is put together, the most severe first. Needs a key that can read. */
        public Iterable<Finding> all(String landscape, FindingsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/findings", null), new String[] {landscape}, query, Options.NONE, Finding.class);
        }
    }

    public final class FlowsApi {

        /** Adds a path to a step that has some, and gives the flow. Needs a key that can write. */
        public Answer<Flow> addPath(String landscape, String flow, String step, NewPath body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows/{flow}/steps/{step}/paths", "application/json"), new String[] {landscape, flow, step}, null, body, Options.NONE, Flow.class);
        }

        /** Adds a path to a step that has some, and gives the flow. Needs a key that can write. */
        public Answer<Flow> addPath(String landscape, String flow, String step, NewPath body, FlowsAddPathQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows/{flow}/steps/{step}/paths", "application/json"), new String[] {landscape, flow, step}, query, body, Options.NONE, Flow.class);
        }

        /** Adds a path to a step that has some, and gives the flow. Needs a key that can write. */
        public Answer<Flow> addPath(String landscape, String flow, String step, NewPath body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows/{flow}/steps/{step}/paths", "application/json"), new String[] {landscape, flow, step}, null, body, options, Flow.class);
        }

        /** Adds a path to a step that has some, and gives the flow. Needs a key that can write. */
        public Answer<Flow> addPath(String landscape, String flow, String step, NewPath body, FlowsAddPathQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows/{flow}/steps/{step}/paths", "application/json"), new String[] {landscape, flow, step}, query, body, options, Flow.class);
        }

        /** Adds a step, also on a path, and gives the flow. Needs a key that can write. */
        public Answer<Flow> addStep(String landscape, String flow, NewStep body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows/{flow}/steps", "application/json"), new String[] {landscape, flow}, null, body, Options.NONE, Flow.class);
        }

        /** Adds a step, also on a path, and gives the flow. Needs a key that can write. */
        public Answer<Flow> addStep(String landscape, String flow, NewStep body, FlowsAddStepQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows/{flow}/steps", "application/json"), new String[] {landscape, flow}, query, body, Options.NONE, Flow.class);
        }

        /** Adds a step, also on a path, and gives the flow. Needs a key that can write. */
        public Answer<Flow> addStep(String landscape, String flow, NewStep body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows/{flow}/steps", "application/json"), new String[] {landscape, flow}, null, body, options, Flow.class);
        }

        /** Adds a step, also on a path, and gives the flow. Needs a key that can write. */
        public Answer<Flow> addStep(String landscape, String flow, NewStep body, FlowsAddStepQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows/{flow}/steps", "application/json"), new String[] {landscape, flow}, query, body, options, Flow.class);
        }

        /** Gives a flow as code for PlantUML. Needs a key that can read. */
        public Answer<byte[]> code(String landscape, String flow) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/code", null), new String[] {landscape, flow}, null, null, Options.NONE, byte[].class);
        }

        /** Gives a flow as code for PlantUML. Needs a key that can read. */
        public Answer<byte[]> code(String landscape, String flow, FlowsCodeQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/code", null), new String[] {landscape, flow}, query, null, Options.NONE, byte[].class);
        }

        /** Gives a flow as code for PlantUML. Needs a key that can read. */
        public Answer<byte[]> code(String landscape, String flow, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/code", null), new String[] {landscape, flow}, null, null, options, byte[].class);
        }

        /** Gives a flow as code for PlantUML. Needs a key that can read. */
        public Answer<byte[]> code(String landscape, String flow, FlowsCodeQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/code", null), new String[] {landscape, flow}, query, null, options, byte[].class);
        }

        /** Adds a flow to a diagram. Needs a key that can write. */
        public Answer<Flow> create(String landscape, NewFlow body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows", "application/json"), new String[] {landscape}, null, body, Options.NONE, Flow.class);
        }

        /** Adds a flow to a diagram. Needs a key that can write. */
        public Answer<Flow> create(String landscape, NewFlow body, FlowsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows", "application/json"), new String[] {landscape}, query, body, Options.NONE, Flow.class);
        }

        /** Adds a flow to a diagram. Needs a key that can write. */
        public Answer<Flow> create(String landscape, NewFlow body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows", "application/json"), new String[] {landscape}, null, body, options, Flow.class);
        }

        /** Adds a flow to a diagram. Needs a key that can write. */
        public Answer<Flow> create(String landscape, NewFlow body, FlowsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows", "application/json"), new String[] {landscape}, query, body, options, Flow.class);
        }

        /** Deletes a flow. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String flow) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/flows/{flow}", null), new String[] {landscape, flow}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a flow. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String flow, FlowsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/flows/{flow}", null), new String[] {landscape, flow}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a flow. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String flow, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/flows/{flow}", null), new String[] {landscape, flow}, null, null, options, Void.class);
        }

        /** Deletes a flow. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String flow, FlowsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/flows/{flow}", null), new String[] {landscape, flow}, query, null, options, Void.class);
        }

        /** Deletes a path with all that's on it, and gives the flow. Needs a key that can write. */
        public Answer<Flow> deletePath(String landscape, String flow, String path) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/flows/{flow}/paths/{path}", null), new String[] {landscape, flow, path}, null, null, Options.NONE, Flow.class);
        }

        /** Deletes a path with all that's on it, and gives the flow. Needs a key that can write. */
        public Answer<Flow> deletePath(String landscape, String flow, String path, FlowsDeletePathQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/flows/{flow}/paths/{path}", null), new String[] {landscape, flow, path}, query, null, Options.NONE, Flow.class);
        }

        /** Deletes a path with all that's on it, and gives the flow. Needs a key that can write. */
        public Answer<Flow> deletePath(String landscape, String flow, String path, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/flows/{flow}/paths/{path}", null), new String[] {landscape, flow, path}, null, null, options, Flow.class);
        }

        /** Deletes a path with all that's on it, and gives the flow. Needs a key that can write. */
        public Answer<Flow> deletePath(String landscape, String flow, String path, FlowsDeletePathQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/flows/{flow}/paths/{path}", null), new String[] {landscape, flow, path}, query, null, options, Flow.class);
        }

        /** Deletes a step with all that's on its paths, and gives the flow. Needs a key that can write. */
        public Answer<Flow> deleteStep(String landscape, String flow, String step) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/flows/{flow}/steps/{step}", null), new String[] {landscape, flow, step}, null, null, Options.NONE, Flow.class);
        }

        /** Deletes a step with all that's on its paths, and gives the flow. Needs a key that can write. */
        public Answer<Flow> deleteStep(String landscape, String flow, String step, FlowsDeleteStepQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/flows/{flow}/steps/{step}", null), new String[] {landscape, flow, step}, query, null, Options.NONE, Flow.class);
        }

        /** Deletes a step with all that's on its paths, and gives the flow. Needs a key that can write. */
        public Answer<Flow> deleteStep(String landscape, String flow, String step, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/flows/{flow}/steps/{step}", null), new String[] {landscape, flow, step}, null, null, options, Flow.class);
        }

        /** Deletes a step with all that's on its paths, and gives the flow. Needs a key that can write. */
        public Answer<Flow> deleteStep(String landscape, String flow, String step, FlowsDeleteStepQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/flows/{flow}/steps/{step}", null), new String[] {landscape, flow, step}, query, null, options, Flow.class);
        }

        /** Gives a flow as a dynamic diagram of C4 for Mermaid. Needs a key that can read. */
        public Answer<byte[]> dynamic(String landscape, String flow) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/dynamic", null), new String[] {landscape, flow}, null, null, Options.NONE, byte[].class);
        }

        /** Gives a flow as a dynamic diagram of C4 for Mermaid. Needs a key that can read. */
        public Answer<byte[]> dynamic(String landscape, String flow, FlowsDynamicQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/dynamic", null), new String[] {landscape, flow}, query, null, Options.NONE, byte[].class);
        }

        /** Gives a flow as a dynamic diagram of C4 for Mermaid. Needs a key that can read. */
        public Answer<byte[]> dynamic(String landscape, String flow, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/dynamic", null), new String[] {landscape, flow}, null, null, options, byte[].class);
        }

        /** Gives a flow as a dynamic diagram of C4 for Mermaid. Needs a key that can read. */
        public Answer<byte[]> dynamic(String landscape, String flow, FlowsDynamicQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/dynamic", null), new String[] {landscape, flow}, query, null, options, byte[].class);
        }

        /** Whether there's a flow. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String flow) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/exists", null), new String[] {landscape, flow}, null, null, Options.NONE, Exists.class);
        }

        /** Whether there's a flow. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String flow, FlowsExistsQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/exists", null), new String[] {landscape, flow}, query, null, Options.NONE, Exists.class);
        }

        /** Whether there's a flow. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String flow, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/exists", null), new String[] {landscape, flow}, null, null, options, Exists.class);
        }

        /** Whether there's a flow. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String flow, FlowsExistsQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/exists", null), new String[] {landscape, flow}, query, null, options, Exists.class);
        }

        /** Gives a flow with all of its steps. Needs a key that can read. */
        public Answer<Flow> get(String landscape, String flow) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}", null), new String[] {landscape, flow}, null, null, Options.NONE, Flow.class);
        }

        /** Gives a flow with all of its steps. Needs a key that can read. */
        public Answer<Flow> get(String landscape, String flow, FlowsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}", null), new String[] {landscape, flow}, query, null, Options.NONE, Flow.class);
        }

        /** Gives a flow with all of its steps. Needs a key that can read. */
        public Answer<Flow> get(String landscape, String flow, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}", null), new String[] {landscape, flow}, null, null, options, Flow.class);
        }

        /** Gives a flow with all of its steps. Needs a key that can read. */
        public Answer<Flow> get(String landscape, String flow, FlowsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}", null), new String[] {landscape, flow}, query, null, options, Flow.class);
        }

        /** Lists flows by name. Needs a key that can read. */
        public Answer<FlowPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows", null), new String[] {landscape}, null, null, Options.NONE, FlowPage.class);
        }

        /** Lists flows by name. Needs a key that can read. */
        public Answer<FlowPage> list(String landscape, FlowsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows", null), new String[] {landscape}, query, null, Options.NONE, FlowPage.class);
        }

        /** Lists flows by name. Needs a key that can read. */
        public Answer<FlowPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows", null), new String[] {landscape}, null, null, options, FlowPage.class);
        }

        /** Lists flows by name. Needs a key that can read. */
        public Answer<FlowPage> list(String landscape, FlowsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows", null), new String[] {landscape}, query, null, options, FlowPage.class);
        }

        /** Lists flows by name. Needs a key that can read. */
        public Iterable<Flow> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/flows", null), new String[] {landscape}, null, Options.NONE, Flow.class);
        }

        /** Lists flows by name. Needs a key that can read. */
        public Iterable<Flow> all(String landscape, FlowsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/flows", null), new String[] {landscape}, query, Options.NONE, Flow.class);
        }

        /** Gives a flow as a sequence diagram for Mermaid. Needs a key that can read. */
        public Answer<byte[]> mermaid(String landscape, String flow) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/mermaid", null), new String[] {landscape, flow}, null, null, Options.NONE, byte[].class);
        }

        /** Gives a flow as a sequence diagram for Mermaid. Needs a key that can read. */
        public Answer<byte[]> mermaid(String landscape, String flow, FlowsMermaidQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/mermaid", null), new String[] {landscape, flow}, query, null, Options.NONE, byte[].class);
        }

        /** Gives a flow as a sequence diagram for Mermaid. Needs a key that can read. */
        public Answer<byte[]> mermaid(String landscape, String flow, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/mermaid", null), new String[] {landscape, flow}, null, null, options, byte[].class);
        }

        /** Gives a flow as a sequence diagram for Mermaid. Needs a key that can read. */
        public Answer<byte[]> mermaid(String landscape, String flow, FlowsMermaidQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/mermaid", null), new String[] {landscape, flow}, query, null, options, byte[].class);
        }

        /** Moves a step with all that's on its paths, also onto a path or out of one, and gives the flow. Needs a key that can write. */
        public Answer<Flow> moveStep(String landscape, String flow, String step, Spot body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows/{flow}/steps/{step}/move", "application/json"), new String[] {landscape, flow, step}, null, body, Options.NONE, Flow.class);
        }

        /** Moves a step with all that's on its paths, also onto a path or out of one, and gives the flow. Needs a key that can write. */
        public Answer<Flow> moveStep(String landscape, String flow, String step, Spot body, FlowsMoveStepQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows/{flow}/steps/{step}/move", "application/json"), new String[] {landscape, flow, step}, query, body, Options.NONE, Flow.class);
        }

        /** Moves a step with all that's on its paths, also onto a path or out of one, and gives the flow. Needs a key that can write. */
        public Answer<Flow> moveStep(String landscape, String flow, String step, Spot body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows/{flow}/steps/{step}/move", "application/json"), new String[] {landscape, flow, step}, null, body, options, Flow.class);
        }

        /** Moves a step with all that's on its paths, also onto a path or out of one, and gives the flow. Needs a key that can write. */
        public Answer<Flow> moveStep(String landscape, String flow, String step, Spot body, FlowsMoveStepQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/flows/{flow}/steps/{step}/move", "application/json"), new String[] {landscape, flow, step}, query, body, options, Flow.class);
        }

        /** Gives a flow as an outline to read. Needs a key that can read. */
        public Answer<byte[]> text(String landscape, String flow) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/text", null), new String[] {landscape, flow}, null, null, Options.NONE, byte[].class);
        }

        /** Gives a flow as an outline to read. Needs a key that can read. */
        public Answer<byte[]> text(String landscape, String flow, FlowsTextQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/text", null), new String[] {landscape, flow}, query, null, Options.NONE, byte[].class);
        }

        /** Gives a flow as an outline to read. Needs a key that can read. */
        public Answer<byte[]> text(String landscape, String flow, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/text", null), new String[] {landscape, flow}, null, null, options, byte[].class);
        }

        /** Gives a flow as an outline to read. Needs a key that can read. */
        public Answer<byte[]> text(String landscape, String flow, FlowsTextQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/text", null), new String[] {landscape, flow}, query, null, options, byte[].class);
        }

        /** Gives a small picture of a flow: its diagram, with the numbers of the steps. Needs a key that can read. */
        public Answer<byte[]> thumbnail(String landscape, String flow) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/thumbnail", null), new String[] {landscape, flow}, null, null, Options.NONE, byte[].class);
        }

        /** Gives a small picture of a flow: its diagram, with the numbers of the steps. Needs a key that can read. */
        public Answer<byte[]> thumbnail(String landscape, String flow, FlowsThumbnailQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/thumbnail", null), new String[] {landscape, flow}, query, null, Options.NONE, byte[].class);
        }

        /** Gives a small picture of a flow: its diagram, with the numbers of the steps. Needs a key that can read. */
        public Answer<byte[]> thumbnail(String landscape, String flow, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/thumbnail", null), new String[] {landscape, flow}, null, null, options, byte[].class);
        }

        /** Gives a small picture of a flow: its diagram, with the numbers of the steps. Needs a key that can read. */
        public Answer<byte[]> thumbnail(String landscape, String flow, FlowsThumbnailQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flows/{flow}/thumbnail", null), new String[] {landscape, flow}, query, null, options, byte[].class);
        }

        /** Says where the small pictures of flows are, and which of them changed. Needs a key that can read. */
        public Answer<ThumbnailPage> thumbnails(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flow-thumbnails", null), new String[] {landscape}, null, null, Options.NONE, ThumbnailPage.class);
        }

        /** Says where the small pictures of flows are, and which of them changed. Needs a key that can read. */
        public Answer<ThumbnailPage> thumbnails(String landscape, FlowsThumbnailsQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flow-thumbnails", null), new String[] {landscape}, query, null, Options.NONE, ThumbnailPage.class);
        }

        /** Says where the small pictures of flows are, and which of them changed. Needs a key that can read. */
        public Answer<ThumbnailPage> thumbnails(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flow-thumbnails", null), new String[] {landscape}, null, null, options, ThumbnailPage.class);
        }

        /** Says where the small pictures of flows are, and which of them changed. Needs a key that can read. */
        public Answer<ThumbnailPage> thumbnails(String landscape, FlowsThumbnailsQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/flow-thumbnails", null), new String[] {landscape}, query, null, options, ThumbnailPage.class);
        }

        /** Says where the small pictures of flows are, and which of them changed. Needs a key that can read. */
        public Iterable<Thumbnail> thumbnailsAll(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/flow-thumbnails", null), new String[] {landscape}, null, Options.NONE, Thumbnail.class);
        }

        /** Says where the small pictures of flows are, and which of them changed. Needs a key that can read. */
        public Iterable<Thumbnail> thumbnailsAll(String landscape, FlowsThumbnailsQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/flow-thumbnails", null), new String[] {landscape}, query, Options.NONE, Thumbnail.class);
        }

        /** Changes some fields of a flow, or all of its steps. Needs a key that can write. */
        public Answer<Flow> update(String landscape, String flow, FlowFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/flows/{flow}", "application/json"), new String[] {landscape, flow}, null, body, Options.NONE, Flow.class);
        }

        /** Changes some fields of a flow, or all of its steps. Needs a key that can write. */
        public Answer<Flow> update(String landscape, String flow, FlowFields body, FlowsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/flows/{flow}", "application/json"), new String[] {landscape, flow}, query, body, Options.NONE, Flow.class);
        }

        /** Changes some fields of a flow, or all of its steps. Needs a key that can write. */
        public Answer<Flow> update(String landscape, String flow, FlowFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/flows/{flow}", "application/json"), new String[] {landscape, flow}, null, body, options, Flow.class);
        }

        /** Changes some fields of a flow, or all of its steps. Needs a key that can write. */
        public Answer<Flow> update(String landscape, String flow, FlowFields body, FlowsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/flows/{flow}", "application/json"), new String[] {landscape, flow}, query, body, options, Flow.class);
        }

        /** Gives a path another name or another place, and gives the flow. Needs a key that can write. */
        public Answer<Flow> updatePath(String landscape, String flow, String path, PathChange body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/flows/{flow}/paths/{path}", "application/json"), new String[] {landscape, flow, path}, null, body, Options.NONE, Flow.class);
        }

        /** Gives a path another name or another place, and gives the flow. Needs a key that can write. */
        public Answer<Flow> updatePath(String landscape, String flow, String path, PathChange body, FlowsUpdatePathQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/flows/{flow}/paths/{path}", "application/json"), new String[] {landscape, flow, path}, query, body, Options.NONE, Flow.class);
        }

        /** Gives a path another name or another place, and gives the flow. Needs a key that can write. */
        public Answer<Flow> updatePath(String landscape, String flow, String path, PathChange body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/flows/{flow}/paths/{path}", "application/json"), new String[] {landscape, flow, path}, null, body, options, Flow.class);
        }

        /** Gives a path another name or another place, and gives the flow. Needs a key that can write. */
        public Answer<Flow> updatePath(String landscape, String flow, String path, PathChange body, FlowsUpdatePathQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/flows/{flow}/paths/{path}", "application/json"), new String[] {landscape, flow, path}, query, body, options, Flow.class);
        }

        /** Changes some fields of a step, wherever it is in the flow, and gives the flow. Needs a key that can write. */
        public Answer<Flow> updateStep(String landscape, String flow, String step, StepFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/flows/{flow}/steps/{step}", "application/json"), new String[] {landscape, flow, step}, null, body, Options.NONE, Flow.class);
        }

        /** Changes some fields of a step, wherever it is in the flow, and gives the flow. Needs a key that can write. */
        public Answer<Flow> updateStep(String landscape, String flow, String step, StepFields body, FlowsUpdateStepQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/flows/{flow}/steps/{step}", "application/json"), new String[] {landscape, flow, step}, query, body, Options.NONE, Flow.class);
        }

        /** Changes some fields of a step, wherever it is in the flow, and gives the flow. Needs a key that can write. */
        public Answer<Flow> updateStep(String landscape, String flow, String step, StepFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/flows/{flow}/steps/{step}", "application/json"), new String[] {landscape, flow, step}, null, body, options, Flow.class);
        }

        /** Changes some fields of a step, wherever it is in the flow, and gives the flow. Needs a key that can write. */
        public Answer<Flow> updateStep(String landscape, String flow, String step, StepFields body, FlowsUpdateStepQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/flows/{flow}/steps/{step}", "application/json"), new String[] {landscape, flow, step}, query, body, options, Flow.class);
        }
    }

    public final class HistoryApi {

        /** Lists what was changed by it one by one, with what was there before. Needs a key that can read. */
        public Answer<SinglePage> changes(String landscape, String event) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/history/{event}/changes", null), new String[] {landscape, event}, null, null, Options.NONE, SinglePage.class);
        }

        /** Lists what was changed by it one by one, with what was there before. Needs a key that can read. */
        public Answer<SinglePage> changes(String landscape, String event, HistoryChangesQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/history/{event}/changes", null), new String[] {landscape, event}, query, null, Options.NONE, SinglePage.class);
        }

        /** Lists what was changed by it one by one, with what was there before. Needs a key that can read. */
        public Answer<SinglePage> changes(String landscape, String event, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/history/{event}/changes", null), new String[] {landscape, event}, null, null, options, SinglePage.class);
        }

        /** Lists what was changed by it one by one, with what was there before. Needs a key that can read. */
        public Answer<SinglePage> changes(String landscape, String event, HistoryChangesQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/history/{event}/changes", null), new String[] {landscape, event}, query, null, options, SinglePage.class);
        }

        /** Lists what was changed by it one by one, with what was there before. Needs a key that can read. */
        public Iterable<Single> changesAll(String landscape, String event) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/history/{event}/changes", null), new String[] {landscape, event}, null, Options.NONE, Single.class);
        }

        /** Lists what was changed by it one by one, with what was there before. Needs a key that can read. */
        public Iterable<Single> changesAll(String landscape, String event, HistoryChangesQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/history/{event}/changes", null), new String[] {landscape, event}, query, Options.NONE, Single.class);
        }

        /** Gives something that was done to a landscape, with how much of each kind it touched. Needs a key that can read. */
        public Answer<EventDetails> get(String landscape, String event) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/history/{event}", null), new String[] {landscape, event}, null, null, Options.NONE, EventDetails.class);
        }

        /** Gives something that was done to a landscape, with how much of each kind it touched. Needs a key that can read. */
        public Answer<EventDetails> get(String landscape, String event, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/history/{event}", null), new String[] {landscape, event}, null, null, options, EventDetails.class);
        }

        /** Lists what was done to a landscape, the latest first. Needs a key that can read. */
        public Answer<EventPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/history", null), new String[] {landscape}, null, null, Options.NONE, EventPage.class);
        }

        /** Lists what was done to a landscape, the latest first. Needs a key that can read. */
        public Answer<EventPage> list(String landscape, HistoryListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/history", null), new String[] {landscape}, query, null, Options.NONE, EventPage.class);
        }

        /** Lists what was done to a landscape, the latest first. Needs a key that can read. */
        public Answer<EventPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/history", null), new String[] {landscape}, null, null, options, EventPage.class);
        }

        /** Lists what was done to a landscape, the latest first. Needs a key that can read. */
        public Answer<EventPage> list(String landscape, HistoryListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/history", null), new String[] {landscape}, query, null, options, EventPage.class);
        }

        /** Lists what was done to a landscape, the latest first. Needs a key that can read. */
        public Iterable<Event> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/history", null), new String[] {landscape}, null, Options.NONE, Event.class);
        }

        /** Lists what was done to a landscape, the latest first. Needs a key that can read. */
        public Iterable<Event> all(String landscape, HistoryListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/history", null), new String[] {landscape}, query, Options.NONE, Event.class);
        }
    }

    public final class ImportsApi {

        /** Begins to import a file into a landscape, or into a proposal. With Expected-Revision only if nothing was changed since. Needs a key that can write. */
        public Answer<Job> begin(String landscape, byte[] body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/imports", "text/plain"), new String[] {landscape}, null, body, Options.NONE, Job.class);
        }

        /** Begins to import a file into a landscape, or into a proposal. With Expected-Revision only if nothing was changed since. Needs a key that can write. */
        public Answer<Job> begin(String landscape, byte[] body, ImportsBeginQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/imports", "text/plain"), new String[] {landscape}, query, body, Options.NONE, Job.class);
        }

        /** Begins to import a file into a landscape, or into a proposal. With Expected-Revision only if nothing was changed since. Needs a key that can write. */
        public Answer<Job> begin(String landscape, byte[] body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/imports", "text/plain"), new String[] {landscape}, null, body, options, Job.class);
        }

        /** Begins to import a file into a landscape, or into a proposal. With Expected-Revision only if nothing was changed since. Needs a key that can write. */
        public Answer<Job> begin(String landscape, byte[] body, ImportsBeginQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/imports", "text/plain"), new String[] {landscape}, query, body, options, Job.class);
        }

        /** Says what importing a file would change, and what's wrong with it. Nothing is changed. Needs a key that can read. */
        public Answer<ImportCheck> check(String landscape, byte[] body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/imports/check", "text/plain"), new String[] {landscape}, null, body, Options.NONE, ImportCheck.class);
        }

        /** Says what importing a file would change, and what's wrong with it. Nothing is changed. Needs a key that can read. */
        public Answer<ImportCheck> check(String landscape, byte[] body, ImportsCheckQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/imports/check", "text/plain"), new String[] {landscape}, query, body, Options.NONE, ImportCheck.class);
        }

        /** Says what importing a file would change, and what's wrong with it. Nothing is changed. Needs a key that can read. */
        public Answer<ImportCheck> check(String landscape, byte[] body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/imports/check", "text/plain"), new String[] {landscape}, null, body, options, ImportCheck.class);
        }

        /** Says what importing a file would change, and what's wrong with it. Nothing is changed. Needs a key that can read. */
        public Answer<ImportCheck> check(String landscape, byte[] body, ImportsCheckQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/imports/check", "text/plain"), new String[] {landscape}, query, body, options, ImportCheck.class);
        }
    }

    public final class InvitationsApi {

        /** Invites people by mail. If the server sends none, the answer has the address of each invitation, this once. Needs a key that can look after the organization. */
        public Answer<AllInvited> create(String organization, Inviting body) {
            return Api.this.one(new Operation("POST", "/organizations/{organization}/invitations", "application/json"), new String[] {organization}, null, body, Options.NONE, AllInvited.class);
        }

        /** Invites people by mail. If the server sends none, the answer has the address of each invitation, this once. Needs a key that can look after the organization. */
        public Answer<AllInvited> create(String organization, Inviting body, Options options) {
            return Api.this.one(new Operation("POST", "/organizations/{organization}/invitations", "application/json"), new String[] {organization}, null, body, options, AllInvited.class);
        }

        /** Lists invitations, the newest first. Needs a key that can look after the organization. */
        public Answer<InvitationPage> list(String organization) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/invitations", null), new String[] {organization}, null, null, Options.NONE, InvitationPage.class);
        }

        /** Lists invitations, the newest first. Needs a key that can look after the organization. */
        public Answer<InvitationPage> list(String organization, InvitationsListQuery query) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/invitations", null), new String[] {organization}, query, null, Options.NONE, InvitationPage.class);
        }

        /** Lists invitations, the newest first. Needs a key that can look after the organization. */
        public Answer<InvitationPage> list(String organization, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/invitations", null), new String[] {organization}, null, null, options, InvitationPage.class);
        }

        /** Lists invitations, the newest first. Needs a key that can look after the organization. */
        public Answer<InvitationPage> list(String organization, InvitationsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/invitations", null), new String[] {organization}, query, null, options, InvitationPage.class);
        }

        /** Lists invitations, the newest first. Needs a key that can look after the organization. */
        public Iterable<Invitation> all(String organization) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/invitations", null), new String[] {organization}, null, Options.NONE, Invitation.class);
        }

        /** Lists invitations, the newest first. Needs a key that can look after the organization. */
        public Iterable<Invitation> all(String organization, InvitationsListQuery query) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/invitations", null), new String[] {organization}, query, Options.NONE, Invitation.class);
        }

        /** Withdraws an invitation that nobody accepted yet. Needs a key that can look after the organization. */
        public Answer<Void> revoke(String organization, String invitation) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/invitations/{invitation}", null), new String[] {organization, invitation}, null, null, Options.NONE, Void.class);
        }

        /** Withdraws an invitation that nobody accepted yet. Needs a key that can look after the organization. */
        public Answer<Void> revoke(String organization, String invitation, Options options) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/invitations/{invitation}", null), new String[] {organization, invitation}, null, null, options, Void.class);
        }
    }

    public final class JobsApi {

        /** Deletes a job that isn't running, with its result. What was imported stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String job) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/jobs/{job}", null), new String[] {landscape, job}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a job that isn't running, with its result. What was imported stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String job, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/jobs/{job}", null), new String[] {landscape, job}, null, null, options, Void.class);
        }

        /** Says how far a job is, and why it failed. Needs a key that can read. */
        public Answer<Job> get(String landscape, String job) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/jobs/{job}", null), new String[] {landscape, job}, null, null, Options.NONE, Job.class);
        }

        /** Says how far a job is, and why it failed. Needs a key that can read. */
        public Answer<Job> get(String landscape, String job, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/jobs/{job}", null), new String[] {landscape, job}, null, null, options, Job.class);
        }

        /** Lists the jobs of this key, the last one first. A key for admins gets all. Needs a key that can read. */
        public Answer<JobPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/jobs", null), new String[] {landscape}, null, null, Options.NONE, JobPage.class);
        }

        /** Lists the jobs of this key, the last one first. A key for admins gets all. Needs a key that can read. */
        public Answer<JobPage> list(String landscape, JobsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/jobs", null), new String[] {landscape}, query, null, Options.NONE, JobPage.class);
        }

        /** Lists the jobs of this key, the last one first. A key for admins gets all. Needs a key that can read. */
        public Answer<JobPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/jobs", null), new String[] {landscape}, null, null, options, JobPage.class);
        }

        /** Lists the jobs of this key, the last one first. A key for admins gets all. Needs a key that can read. */
        public Answer<JobPage> list(String landscape, JobsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/jobs", null), new String[] {landscape}, query, null, options, JobPage.class);
        }

        /** Lists the jobs of this key, the last one first. A key for admins gets all. Needs a key that can read. */
        public Iterable<Job> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/jobs", null), new String[] {landscape}, null, Options.NONE, Job.class);
        }

        /** Lists the jobs of this key, the last one first. A key for admins gets all. Needs a key that can read. */
        public Iterable<Job> all(String landscape, JobsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/jobs", null), new String[] {landscape}, query, Options.NONE, Job.class);
        }

        /** Gives what a job made: a file, or for an import what it changed. Needs a key that can read. */
        public Answer<byte[]> result(String landscape, String job) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/jobs/{job}/result", null), new String[] {landscape, job}, null, null, Options.NONE, byte[].class);
        }

        /** Gives what a job made: a file, or for an import what it changed. Needs a key that can read. */
        public Answer<byte[]> result(String landscape, String job, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/jobs/{job}/result", null), new String[] {landscape, job}, null, null, options, byte[].class);
        }
    }

    public final class LandscapeTechnologiesApi {

        /** Adds a technology that only this landscape has. Needs a key that can write. */
        public Answer<Technology> create(String landscape, NewLandscapeTechnology body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/technologies", "application/json"), new String[] {landscape}, null, body, Options.NONE, Technology.class);
        }

        /** Adds a technology that only this landscape has. Needs a key that can write. */
        public Answer<Technology> create(String landscape, NewLandscapeTechnology body, LandscapeTechnologiesCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/technologies", "application/json"), new String[] {landscape}, query, body, Options.NONE, Technology.class);
        }

        /** Adds a technology that only this landscape has. Needs a key that can write. */
        public Answer<Technology> create(String landscape, NewLandscapeTechnology body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/technologies", "application/json"), new String[] {landscape}, null, body, options, Technology.class);
        }

        /** Adds a technology that only this landscape has. Needs a key that can write. */
        public Answer<Technology> create(String landscape, NewLandscapeTechnology body, LandscapeTechnologiesCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/technologies", "application/json"), new String[] {landscape}, query, body, options, Technology.class);
        }

        /** Takes a technology out of a landscape, and off all that has it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String technology) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/technologies/{technology}", null), new String[] {landscape, technology}, null, null, Options.NONE, Void.class);
        }

        /** Takes a technology out of a landscape, and off all that has it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String technology, LandscapeTechnologiesDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/technologies/{technology}", null), new String[] {landscape, technology}, query, null, Options.NONE, Void.class);
        }

        /** Takes a technology out of a landscape, and off all that has it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String technology, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/technologies/{technology}", null), new String[] {landscape, technology}, null, null, options, Void.class);
        }

        /** Takes a technology out of a landscape, and off all that has it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String technology, LandscapeTechnologiesDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/technologies/{technology}", null), new String[] {landscape, technology}, query, null, options, Void.class);
        }

        /** Gives a technology that a landscape knows. Needs a key that can read. */
        public Answer<Technology> get(String landscape, String technology) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/technologies/{technology}", null), new String[] {landscape, technology}, null, null, Options.NONE, Technology.class);
        }

        /** Gives a technology that a landscape knows. Needs a key that can read. */
        public Answer<Technology> get(String landscape, String technology, LandscapeTechnologiesGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/technologies/{technology}", null), new String[] {landscape, technology}, query, null, Options.NONE, Technology.class);
        }

        /** Gives a technology that a landscape knows. Needs a key that can read. */
        public Answer<Technology> get(String landscape, String technology, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/technologies/{technology}", null), new String[] {landscape, technology}, null, null, options, Technology.class);
        }

        /** Gives a technology that a landscape knows. Needs a key that can read. */
        public Answer<Technology> get(String landscape, String technology, LandscapeTechnologiesGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/technologies/{technology}", null), new String[] {landscape, technology}, query, null, options, Technology.class);
        }

        /** Lists the technologies that a landscape knows, by name. Needs a key that can read. */
        public Answer<TechnologyPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/technologies", null), new String[] {landscape}, null, null, Options.NONE, TechnologyPage.class);
        }

        /** Lists the technologies that a landscape knows, by name. Needs a key that can read. */
        public Answer<TechnologyPage> list(String landscape, LandscapeTechnologiesListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/technologies", null), new String[] {landscape}, query, null, Options.NONE, TechnologyPage.class);
        }

        /** Lists the technologies that a landscape knows, by name. Needs a key that can read. */
        public Answer<TechnologyPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/technologies", null), new String[] {landscape}, null, null, options, TechnologyPage.class);
        }

        /** Lists the technologies that a landscape knows, by name. Needs a key that can read. */
        public Answer<TechnologyPage> list(String landscape, LandscapeTechnologiesListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/technologies", null), new String[] {landscape}, query, null, options, TechnologyPage.class);
        }

        /** Lists the technologies that a landscape knows, by name. Needs a key that can read. */
        public Iterable<Technology> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/technologies", null), new String[] {landscape}, null, Options.NONE, Technology.class);
        }

        /** Lists the technologies that a landscape knows, by name. Needs a key that can read. */
        public Iterable<Technology> all(String landscape, LandscapeTechnologiesListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/technologies", null), new String[] {landscape}, query, Options.NONE, Technology.class);
        }

        /** Changes some fields of a technology in a landscape. Needs a key that can write. */
        public Answer<Technology> update(String landscape, String technology, LandscapeTechnologyFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/technologies/{technology}", "application/json"), new String[] {landscape, technology}, null, body, Options.NONE, Technology.class);
        }

        /** Changes some fields of a technology in a landscape. Needs a key that can write. */
        public Answer<Technology> update(String landscape, String technology, LandscapeTechnologyFields body, LandscapeTechnologiesUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/technologies/{technology}", "application/json"), new String[] {landscape, technology}, query, body, Options.NONE, Technology.class);
        }

        /** Changes some fields of a technology in a landscape. Needs a key that can write. */
        public Answer<Technology> update(String landscape, String technology, LandscapeTechnologyFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/technologies/{technology}", "application/json"), new String[] {landscape, technology}, null, body, options, Technology.class);
        }

        /** Changes some fields of a technology in a landscape. Needs a key that can write. */
        public Answer<Technology> update(String landscape, String technology, LandscapeTechnologyFields body, LandscapeTechnologiesUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/technologies/{technology}", "application/json"), new String[] {landscape, technology}, query, body, options, Technology.class);
        }
    }

    public final class LandscapesApi {

        /** Copies a landscape to another organization, for which it needs a key too. Needs a key that can look after the organization. */
        public Answer<LandscapeSummary> copy(String landscape, CopyingTo body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/copy", "application/json"), new String[] {landscape}, null, body, Options.NONE, LandscapeSummary.class);
        }

        /** Copies a landscape to another organization, for which it needs a key too. Needs a key that can look after the organization. */
        public Answer<LandscapeSummary> copy(String landscape, CopyingTo body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/copy", "application/json"), new String[] {landscape}, null, body, options, LandscapeSummary.class);
        }

        /** Adds a landscape: an empty one, or with what's in a project. Needs a key that can look after the organization. */
        public Answer<LandscapeDetails> create(NewLandscape body) {
            return Api.this.one(new Operation("POST", "/landscapes", "application/json"), new String[] {}, null, body, Options.NONE, LandscapeDetails.class);
        }

        /** Adds a landscape: an empty one, or with what's in a project. Needs a key that can look after the organization. */
        public Answer<LandscapeDetails> create(NewLandscape body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes", "application/json"), new String[] {}, null, body, options, LandscapeDetails.class);
        }

        /** Takes a landscape away from everybody. Needs a key that can look after the organization. */
        public Answer<Void> delete(String landscape) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}", null), new String[] {landscape}, null, null, Options.NONE, Void.class);
        }

        /** Takes a landscape away from everybody. Needs a key that can look after the organization. */
        public Answer<Void> delete(String landscape, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}", null), new String[] {landscape}, null, null, options, Void.class);
        }

        /** Makes another landscape in the same organization with all that's in this one now. Needs a key that can look after the organization. */
        public Answer<LandscapeDetails> duplicate(String landscape, Duplicating body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/duplicate", "application/json"), new String[] {landscape}, null, body, Options.NONE, LandscapeDetails.class);
        }

        /** Makes another landscape in the same organization with all that's in this one now. Needs a key that can look after the organization. */
        public Answer<LandscapeDetails> duplicate(String landscape, Duplicating body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/duplicate", "application/json"), new String[] {landscape}, null, body, options, LandscapeDetails.class);
        }

        /** Gives a landscape, without what's in it. Needs a key that can read. */
        public Answer<LandscapeDetails> get(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}", null), new String[] {landscape}, null, null, Options.NONE, LandscapeDetails.class);
        }

        /** Gives a landscape, without what's in it. Needs a key that can read. */
        public Answer<LandscapeDetails> get(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}", null), new String[] {landscape}, null, null, options, LandscapeDetails.class);
        }

        /** Lists the landscapes that the key is for, by name. Needs a key that can read. */
        public Answer<LandscapeSummaryPage> list() {
            return Api.this.one(new Operation("GET", "/landscapes", null), new String[] {}, null, null, Options.NONE, LandscapeSummaryPage.class);
        }

        /** Lists the landscapes that the key is for, by name. Needs a key that can read. */
        public Answer<LandscapeSummaryPage> list(LandscapesListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes", null), new String[] {}, query, null, Options.NONE, LandscapeSummaryPage.class);
        }

        /** Lists the landscapes that the key is for, by name. Needs a key that can read. */
        public Answer<LandscapeSummaryPage> list(Options options) {
            return Api.this.one(new Operation("GET", "/landscapes", null), new String[] {}, null, null, options, LandscapeSummaryPage.class);
        }

        /** Lists the landscapes that the key is for, by name. Needs a key that can read. */
        public Answer<LandscapeSummaryPage> list(LandscapesListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes", null), new String[] {}, query, null, options, LandscapeSummaryPage.class);
        }

        /** Lists the landscapes that the key is for, by name. Needs a key that can read. */
        public Iterable<LandscapeSummary> all() {
            return Api.this.all(new Operation("GET", "/landscapes", null), new String[] {}, null, Options.NONE, LandscapeSummary.class);
        }

        /** Lists the landscapes that the key is for, by name. Needs a key that can read. */
        public Iterable<LandscapeSummary> all(LandscapesListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes", null), new String[] {}, query, Options.NONE, LandscapeSummary.class);
        }

        /** Tells what a copy to another organization would have, and what would stay behind. Needs a key that can look after the organization. */
        public Answer<CopyPreview> previewCopy(String landscape, CopyingTo body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/copy/preview", "application/json"), new String[] {landscape}, null, body, Options.NONE, CopyPreview.class);
        }

        /** Tells what a copy to another organization would have, and what would stay behind. Needs a key that can look after the organization. */
        public Answer<CopyPreview> previewCopy(String landscape, CopyingTo body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/copy/preview", "application/json"), new String[] {landscape}, null, body, options, CopyPreview.class);
        }

        /** Changes the name or the description of a landscape. Needs a key that can write. */
        public Answer<LandscapeDetails> update(String landscape, LandscapeFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}", "application/json"), new String[] {landscape}, null, body, Options.NONE, LandscapeDetails.class);
        }

        /** Changes the name or the description of a landscape. Needs a key that can write. */
        public Answer<LandscapeDetails> update(String landscape, LandscapeFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}", "application/json"), new String[] {landscape}, null, body, options, LandscapeDetails.class);
        }
    }

    public final class LinksApi {

        /** Makes a link for people without an account. Its address is told this once. Needs a key that can write. */
        public Answer<GivenLink> create(String landscape, NewLink body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/links", "application/json"), new String[] {landscape}, null, body, Options.NONE, GivenLink.class);
        }

        /** Makes a link for people without an account. Its address is told this once. Needs a key that can write. */
        public Answer<GivenLink> create(String landscape, NewLink body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/links", "application/json"), new String[] {landscape}, null, body, options, GivenLink.class);
        }

        /** Revokes a link for good. Whoever has it open sees nothing any more. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String link) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/links/{link}", null), new String[] {landscape, link}, null, null, Options.NONE, Void.class);
        }

        /** Revokes a link for good. Whoever has it open sees nothing any more. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String link, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/links/{link}", null), new String[] {landscape, link}, null, null, options, Void.class);
        }

        /** Gives a link without its address, which nobody has any more. Needs a key that can write. */
        public Answer<LinkInfo> get(String landscape, String link) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/links/{link}", null), new String[] {landscape, link}, null, null, Options.NONE, LinkInfo.class);
        }

        /** Gives a link without its address, which nobody has any more. Needs a key that can write. */
        public Answer<LinkInfo> get(String landscape, String link, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/links/{link}", null), new String[] {landscape, link}, null, null, options, LinkInfo.class);
        }

        /** Lists the links to a landscape, the newest first, without their addresses. Needs a key that can write. */
        public Answer<LinkInfoPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/links", null), new String[] {landscape}, null, null, Options.NONE, LinkInfoPage.class);
        }

        /** Lists the links to a landscape, the newest first, without their addresses. Needs a key that can write. */
        public Answer<LinkInfoPage> list(String landscape, LinksListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/links", null), new String[] {landscape}, query, null, Options.NONE, LinkInfoPage.class);
        }

        /** Lists the links to a landscape, the newest first, without their addresses. Needs a key that can write. */
        public Answer<LinkInfoPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/links", null), new String[] {landscape}, null, null, options, LinkInfoPage.class);
        }

        /** Lists the links to a landscape, the newest first, without their addresses. Needs a key that can write. */
        public Answer<LinkInfoPage> list(String landscape, LinksListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/links", null), new String[] {landscape}, query, null, options, LinkInfoPage.class);
        }

        /** Lists the links to a landscape, the newest first, without their addresses. Needs a key that can write. */
        public Iterable<LinkInfo> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/links", null), new String[] {landscape}, null, Options.NONE, LinkInfo.class);
        }

        /** Lists the links to a landscape, the newest first, without their addresses. Needs a key that can write. */
        public Iterable<LinkInfo> all(String landscape, LinksListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/links", null), new String[] {landscape}, query, Options.NONE, LinkInfo.class);
        }

        /** Gives a link another address, which is told this once, and closes the one before. Needs a key that can write. */
        public Answer<GivenLink> rotate(String landscape, String link) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/links/{link}/rotate", null), new String[] {landscape, link}, null, null, Options.NONE, GivenLink.class);
        }

        /** Gives a link another address, which is told this once, and closes the one before. Needs a key that can write. */
        public Answer<GivenLink> rotate(String landscape, String link, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/links/{link}/rotate", null), new String[] {landscape, link}, null, null, options, GivenLink.class);
        }

        /** Changes a link: its name, password, end, how much it shows, or which pages can have it in a frame. Needs a key that can write. */
        public Answer<LinkInfo> update(String landscape, String link, ChangedLink body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/links/{link}", "application/json"), new String[] {landscape, link}, null, body, Options.NONE, LinkInfo.class);
        }

        /** Changes a link: its name, password, end, how much it shows, or which pages can have it in a frame. Needs a key that can write. */
        public Answer<LinkInfo> update(String landscape, String link, ChangedLink body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/links/{link}", "application/json"), new String[] {landscape, link}, null, body, options, LinkInfo.class);
        }
    }

    public final class MembersApi {

        /** Takes somebody out of the organization, unless they're an admin. Needs a key that can look after the organization. */
        public Answer<Void> delete(String organization, String member) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/members/{member}", null), new String[] {organization, member}, null, null, Options.NONE, Void.class);
        }

        /** Takes somebody out of the organization, unless they're an admin. Needs a key that can look after the organization. */
        public Answer<Void> delete(String organization, String member, Options options) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/members/{member}", null), new String[] {organization, member}, null, null, options, Void.class);
        }

        /** Gives somebody of the organization. Needs a key that can read. */
        public Answer<Member> get(String organization, String member) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/members/{member}", null), new String[] {organization, member}, null, null, Options.NONE, Member.class);
        }

        /** Gives somebody of the organization. Needs a key that can read. */
        public Answer<Member> get(String organization, String member, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/members/{member}", null), new String[] {organization, member}, null, null, options, Member.class);
        }

        /** Lists the people of the organization by name. Only a key for admins sees their addresses and what they were given. Needs a key that can read. */
        public Answer<MemberPage> list(String organization) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/members", null), new String[] {organization}, null, null, Options.NONE, MemberPage.class);
        }

        /** Lists the people of the organization by name. Only a key for admins sees their addresses and what they were given. Needs a key that can read. */
        public Answer<MemberPage> list(String organization, MembersListQuery query) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/members", null), new String[] {organization}, query, null, Options.NONE, MemberPage.class);
        }

        /** Lists the people of the organization by name. Only a key for admins sees their addresses and what they were given. Needs a key that can read. */
        public Answer<MemberPage> list(String organization, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/members", null), new String[] {organization}, null, null, options, MemberPage.class);
        }

        /** Lists the people of the organization by name. Only a key for admins sees their addresses and what they were given. Needs a key that can read. */
        public Answer<MemberPage> list(String organization, MembersListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/members", null), new String[] {organization}, query, null, options, MemberPage.class);
        }

        /** Lists the people of the organization by name. Only a key for admins sees their addresses and what they were given. Needs a key that can read. */
        public Iterable<Member> all(String organization) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/members", null), new String[] {organization}, null, Options.NONE, Member.class);
        }

        /** Lists the people of the organization by name. Only a key for admins sees their addresses and what they were given. Needs a key that can read. */
        public Iterable<Member> all(String organization, MembersListQuery query) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/members", null), new String[] {organization}, query, Options.NONE, Member.class);
        }

        /** Changes what somebody may do. Admins are only made and changed by people. Needs a key that can look after the organization. */
        public Answer<Member> update(String organization, String member, MemberFields body) {
            return Api.this.one(new Operation("PATCH", "/organizations/{organization}/members/{member}", "application/json"), new String[] {organization, member}, null, body, Options.NONE, Member.class);
        }

        /** Changes what somebody may do. Admins are only made and changed by people. Needs a key that can look after the organization. */
        public Answer<Member> update(String organization, String member, MemberFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/organizations/{organization}/members/{member}", "application/json"), new String[] {organization, member}, null, body, options, Member.class);
        }
    }

    public final class MemoriesApi {

        /** Says that a memory is still right. Needs a key that can write. */
        public Answer<Memory> confirm(String landscape, String memory) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/memories/{memory}/confirm", null), new String[] {landscape, memory}, null, null, Options.NONE, Memory.class);
        }

        /** Says that a memory is still right. Needs a key that can write. */
        public Answer<Memory> confirm(String landscape, String memory, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/memories/{memory}/confirm", null), new String[] {landscape, memory}, null, null, options, Memory.class);
        }

        /** Notes something, confirms the same that's there, or takes the place of an older one. If there are some like it, nothing is kept and they're told. Needs a key that can write. */
        public Answer<Remembered> create(String landscape, NewMemory body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/memories", "application/json"), new String[] {landscape}, null, body, Options.NONE, Remembered.class);
        }

        /** Notes something, confirms the same that's there, or takes the place of an older one. If there are some like it, nothing is kept and they're told. Needs a key that can write. */
        public Answer<Remembered> create(String landscape, NewMemory body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/memories", "application/json"), new String[] {landscape}, null, body, options, Remembered.class);
        }

        /** Deletes a memory. Those that it took the place of count again. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String memory) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/memories/{memory}", null), new String[] {landscape, memory}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a memory. Those that it took the place of count again. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String memory, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/memories/{memory}", null), new String[] {landscape, memory}, null, null, options, Void.class);
        }

        /** Gives a memory. Needs a key that can read. */
        public Answer<LandscapeMemory> get(String landscape, String memory) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/memories/{memory}", null), new String[] {landscape, memory}, null, null, Options.NONE, LandscapeMemory.class);
        }

        /** Gives a memory. Needs a key that can read. */
        public Answer<LandscapeMemory> get(String landscape, String memory, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/memories/{memory}", null), new String[] {landscape, memory}, null, null, options, LandscapeMemory.class);
        }

        /** Lists what people and programs noted, what was confirmed last first. Needs a key that can read. */
        public Answer<LandscapeMemoryPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/memories", null), new String[] {landscape}, null, null, Options.NONE, LandscapeMemoryPage.class);
        }

        /** Lists what people and programs noted, what was confirmed last first. Needs a key that can read. */
        public Answer<LandscapeMemoryPage> list(String landscape, MemoriesListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/memories", null), new String[] {landscape}, query, null, Options.NONE, LandscapeMemoryPage.class);
        }

        /** Lists what people and programs noted, what was confirmed last first. Needs a key that can read. */
        public Answer<LandscapeMemoryPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/memories", null), new String[] {landscape}, null, null, options, LandscapeMemoryPage.class);
        }

        /** Lists what people and programs noted, what was confirmed last first. Needs a key that can read. */
        public Answer<LandscapeMemoryPage> list(String landscape, MemoriesListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/memories", null), new String[] {landscape}, query, null, options, LandscapeMemoryPage.class);
        }

        /** Lists what people and programs noted, what was confirmed last first. Needs a key that can read. */
        public Iterable<LandscapeMemory> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/memories", null), new String[] {landscape}, null, Options.NONE, LandscapeMemory.class);
        }

        /** Lists what people and programs noted, what was confirmed last first. Needs a key that can read. */
        public Iterable<LandscapeMemory> all(String landscape, MemoriesListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/memories", null), new String[] {landscape}, query, Options.NONE, LandscapeMemory.class);
        }

        /** Finds the memories that come closest to a question by their words. Needs a key that can read. */
        public Answer<RecalledMemories> recall(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/memory-answers", null), new String[] {landscape}, null, null, Options.NONE, RecalledMemories.class);
        }

        /** Finds the memories that come closest to a question by their words. Needs a key that can read. */
        public Answer<RecalledMemories> recall(String landscape, MemoriesRecallQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/memory-answers", null), new String[] {landscape}, query, null, Options.NONE, RecalledMemories.class);
        }

        /** Finds the memories that come closest to a question by their words. Needs a key that can read. */
        public Answer<RecalledMemories> recall(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/memory-answers", null), new String[] {landscape}, null, null, options, RecalledMemories.class);
        }

        /** Finds the memories that come closest to a question by their words. Needs a key that can read. */
        public Answer<RecalledMemories> recall(String landscape, MemoriesRecallQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/memory-answers", null), new String[] {landscape}, query, null, options, RecalledMemories.class);
        }

        /** Changes how a memory is written. Needs a key that can write. */
        public Answer<Memory> update(String landscape, String memory, MemoryFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/memories/{memory}", "application/json"), new String[] {landscape, memory}, null, body, Options.NONE, Memory.class);
        }

        /** Changes how a memory is written. Needs a key that can write. */
        public Answer<Memory> update(String landscape, String memory, MemoryFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/memories/{memory}", "application/json"), new String[] {landscape, memory}, null, body, options, Memory.class);
        }
    }

    public final class ObjectsApi {

        /** Adds an object to the model. Needs a key that can write. */
        public Answer<ModelObject> create(String landscape, NewObject body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/objects", "application/json"), new String[] {landscape}, null, body, Options.NONE, ModelObject.class);
        }

        /** Adds an object to the model. Needs a key that can write. */
        public Answer<ModelObject> create(String landscape, NewObject body, ObjectsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/objects", "application/json"), new String[] {landscape}, query, body, Options.NONE, ModelObject.class);
        }

        /** Adds an object to the model. Needs a key that can write. */
        public Answer<ModelObject> create(String landscape, NewObject body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/objects", "application/json"), new String[] {landscape}, null, body, options, ModelObject.class);
        }

        /** Adds an object to the model. Needs a key that can write. */
        public Answer<ModelObject> create(String landscape, NewObject body, ObjectsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/objects", "application/json"), new String[] {landscape}, query, body, options, ModelObject.class);
        }

        /** Gives a table with a row for each object. Needs a key that can read. */
        public Answer<byte[]> csv(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects.csv", null), new String[] {landscape}, null, null, Options.NONE, byte[].class);
        }

        /** Gives a table with a row for each object. Needs a key that can read. */
        public Answer<byte[]> csv(String landscape, ObjectsCsvQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects.csv", null), new String[] {landscape}, query, null, Options.NONE, byte[].class);
        }

        /** Gives a table with a row for each object. Needs a key that can read. */
        public Answer<byte[]> csv(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects.csv", null), new String[] {landscape}, null, null, options, byte[].class);
        }

        /** Gives a table with a row for each object. Needs a key that can read. */
        public Answer<byte[]> csv(String landscape, ObjectsCsvQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects.csv", null), new String[] {landscape}, query, null, options, byte[].class);
        }

        /** Deletes an object with all that's in it, and its connections. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String object) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, null, null, Options.NONE, Void.class);
        }

        /** Deletes an object with all that's in it, and its connections. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String object, ObjectsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, query, null, Options.NONE, Void.class);
        }

        /** Deletes an object with all that's in it, and its connections. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String object, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, null, null, options, Void.class);
        }

        /** Deletes an object with all that's in it, and its connections. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String object, ObjectsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, query, null, options, Void.class);
        }

        /** Lists what an object needs and what needs it. Needs a key that can read. */
        public Answer<DependencyPage> dependencies(String landscape, String object) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}/dependencies", null), new String[] {landscape, object}, null, null, Options.NONE, DependencyPage.class);
        }

        /** Lists what an object needs and what needs it. Needs a key that can read. */
        public Answer<DependencyPage> dependencies(String landscape, String object, ObjectsDependenciesQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}/dependencies", null), new String[] {landscape, object}, query, null, Options.NONE, DependencyPage.class);
        }

        /** Lists what an object needs and what needs it. Needs a key that can read. */
        public Answer<DependencyPage> dependencies(String landscape, String object, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}/dependencies", null), new String[] {landscape, object}, null, null, options, DependencyPage.class);
        }

        /** Lists what an object needs and what needs it. Needs a key that can read. */
        public Answer<DependencyPage> dependencies(String landscape, String object, ObjectsDependenciesQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}/dependencies", null), new String[] {landscape, object}, query, null, options, DependencyPage.class);
        }

        /** Lists what an object needs and what needs it. Needs a key that can read. */
        public Iterable<Dependency> dependenciesAll(String landscape, String object) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/objects/{object}/dependencies", null), new String[] {landscape, object}, null, Options.NONE, Dependency.class);
        }

        /** Lists what an object needs and what needs it. Needs a key that can read. */
        public Iterable<Dependency> dependenciesAll(String landscape, String object, ObjectsDependenciesQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/objects/{object}/dependencies", null), new String[] {landscape, object}, query, Options.NONE, Dependency.class);
        }

        /** Gives what each object needs and what needs it, all at once. Needs a key that can read. */
        public Answer<byte[]> dependenciesJson(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/dependencies.json", null), new String[] {landscape}, null, null, Options.NONE, byte[].class);
        }

        /** Gives what each object needs and what needs it, all at once. Needs a key that can read. */
        public Answer<byte[]> dependenciesJson(String landscape, ObjectsDependenciesJsonQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/dependencies.json", null), new String[] {landscape}, query, null, Options.NONE, byte[].class);
        }

        /** Gives what each object needs and what needs it, all at once. Needs a key that can read. */
        public Answer<byte[]> dependenciesJson(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/dependencies.json", null), new String[] {landscape}, null, null, options, byte[].class);
        }

        /** Gives what each object needs and what needs it, all at once. Needs a key that can read. */
        public Answer<byte[]> dependenciesJson(String landscape, ObjectsDependenciesJsonQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/dependencies.json", null), new String[] {landscape}, query, null, options, byte[].class);
        }

        /** Gives an object. Needs a key that can read. */
        public Answer<ModelObject> get(String landscape, String object) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, null, null, Options.NONE, ModelObject.class);
        }

        /** Gives an object. Needs a key that can read. */
        public Answer<ModelObject> get(String landscape, String object, ObjectsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, query, null, Options.NONE, ModelObject.class);
        }

        /** Gives an object. Needs a key that can read. */
        public Answer<ModelObject> get(String landscape, String object, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, null, null, options, ModelObject.class);
        }

        /** Gives an object. Needs a key that can read. */
        public Answer<ModelObject> get(String landscape, String object, ObjectsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, query, null, options, ModelObject.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Answer<ObjectPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, null, null, Options.NONE, ObjectPage.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Answer<ObjectPage> list(String landscape, ObjectsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, query, null, Options.NONE, ObjectPage.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Answer<ObjectPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, null, null, options, ObjectPage.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Answer<ObjectPage> list(String landscape, ObjectsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, query, null, options, ObjectPage.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Iterable<ModelObject> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, null, Options.NONE, ModelObject.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Iterable<ModelObject> all(String landscape, ObjectsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, query, Options.NONE, ModelObject.class);
        }

        /** Changes some fields of an object, moves it, or makes it another kind. Needs a key that can write. */
        public Answer<ModelObject> update(String landscape, String object, ObjectFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/objects/{object}", "application/json"), new String[] {landscape, object}, null, body, Options.NONE, ModelObject.class);
        }

        /** Changes some fields of an object, moves it, or makes it another kind. Needs a key that can write. */
        public Answer<ModelObject> update(String landscape, String object, ObjectFields body, ObjectsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/objects/{object}", "application/json"), new String[] {landscape, object}, query, body, Options.NONE, ModelObject.class);
        }

        /** Changes some fields of an object, moves it, or makes it another kind. Needs a key that can write. */
        public Answer<ModelObject> update(String landscape, String object, ObjectFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/objects/{object}", "application/json"), new String[] {landscape, object}, null, body, options, ModelObject.class);
        }

        /** Changes some fields of an object, moves it, or makes it another kind. Needs a key that can write. */
        public Answer<ModelObject> update(String landscape, String object, ObjectFields body, ObjectsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/objects/{object}", "application/json"), new String[] {landscape, object}, query, body, options, ModelObject.class);
        }
    }

    public final class OrganizationHistoryApi {

        /** Gives something that was done to one of them. Needs a key that can read. */
        public Answer<EventDetails> get(String organization, String event) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/history/{event}", null), new String[] {organization, event}, null, null, Options.NONE, EventDetails.class);
        }

        /** Gives something that was done to one of them. Needs a key that can read. */
        public Answer<EventDetails> get(String organization, String event, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/history/{event}", null), new String[] {organization, event}, null, null, options, EventDetails.class);
        }

        /** Lists what was done to all landscapes that the key is for, the latest first. Needs a key that can read. */
        public Answer<EventPage> list(String organization) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/history", null), new String[] {organization}, null, null, Options.NONE, EventPage.class);
        }

        /** Lists what was done to all landscapes that the key is for, the latest first. Needs a key that can read. */
        public Answer<EventPage> list(String organization, OrganizationHistoryListQuery query) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/history", null), new String[] {organization}, query, null, Options.NONE, EventPage.class);
        }

        /** Lists what was done to all landscapes that the key is for, the latest first. Needs a key that can read. */
        public Answer<EventPage> list(String organization, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/history", null), new String[] {organization}, null, null, options, EventPage.class);
        }

        /** Lists what was done to all landscapes that the key is for, the latest first. Needs a key that can read. */
        public Answer<EventPage> list(String organization, OrganizationHistoryListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/history", null), new String[] {organization}, query, null, options, EventPage.class);
        }

        /** Lists what was done to all landscapes that the key is for, the latest first. Needs a key that can read. */
        public Iterable<Event> all(String organization) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/history", null), new String[] {organization}, null, Options.NONE, Event.class);
        }

        /** Lists what was done to all landscapes that the key is for, the latest first. Needs a key that can read. */
        public Iterable<Event> all(String organization, OrganizationHistoryListQuery query) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/history", null), new String[] {organization}, query, Options.NONE, Event.class);
        }
    }

    public final class OrganizationStatisticsApi {

        /** Lists the records that were changed in all of them, those with the most changes first. Needs a key that can read. */
        public Answer<EntityPage> byEntity(String organization) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/statistics/by-entity", null), new String[] {organization}, null, null, Options.NONE, EntityPage.class);
        }

        /** Lists the records that were changed in all of them, those with the most changes first. Needs a key that can read. */
        public Answer<EntityPage> byEntity(String organization, OrganizationStatisticsByEntityQuery query) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/statistics/by-entity", null), new String[] {organization}, query, null, Options.NONE, EntityPage.class);
        }

        /** Lists the records that were changed in all of them, those with the most changes first. Needs a key that can read. */
        public Answer<EntityPage> byEntity(String organization, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/statistics/by-entity", null), new String[] {organization}, null, null, options, EntityPage.class);
        }

        /** Lists the records that were changed in all of them, those with the most changes first. Needs a key that can read. */
        public Answer<EntityPage> byEntity(String organization, OrganizationStatisticsByEntityQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/statistics/by-entity", null), new String[] {organization}, query, null, options, EntityPage.class);
        }

        /** Lists the records that were changed in all of them, those with the most changes first. Needs a key that can read. */
        public Iterable<Entity> byEntityAll(String organization) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/statistics/by-entity", null), new String[] {organization}, null, Options.NONE, Entity.class);
        }

        /** Lists the records that were changed in all of them, those with the most changes first. Needs a key that can read. */
        public Iterable<Entity> byEntityAll(String organization, OrganizationStatisticsByEntityQuery query) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/statistics/by-entity", null), new String[] {organization}, query, Options.NONE, Entity.class);
        }

        /** Counts what was done to all landscapes that the key is for. Needs a key that can read. */
        public Answer<ByType> byType(String organization) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/statistics/by-type", null), new String[] {organization}, null, null, Options.NONE, ByType.class);
        }

        /** Counts what was done to all landscapes that the key is for. Needs a key that can read. */
        public Answer<ByType> byType(String organization, OrganizationStatisticsByTypeQuery query) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/statistics/by-type", null), new String[] {organization}, query, null, Options.NONE, ByType.class);
        }

        /** Counts what was done to all landscapes that the key is for. Needs a key that can read. */
        public Answer<ByType> byType(String organization, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/statistics/by-type", null), new String[] {organization}, null, null, options, ByType.class);
        }

        /** Counts what was done to all landscapes that the key is for. Needs a key that can read. */
        public Answer<ByType> byType(String organization, OrganizationStatisticsByTypeQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/statistics/by-type", null), new String[] {organization}, query, null, options, ByType.class);
        }
    }

    public final class OrganizationsApi {

        /** Gives the organization, with what it decided. Needs a key that can read. */
        public Answer<Organization> get(String organization) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}", null), new String[] {organization}, null, null, Options.NONE, Organization.class);
        }

        /** Gives the organization, with what it decided. Needs a key that can read. */
        public Answer<Organization> get(String organization, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}", null), new String[] {organization}, null, null, options, Organization.class);
        }

        /** Lists the organization of the key, which is the only one. Needs a key that can read. */
        public Answer<OrganizationPage> list() {
            return Api.this.one(new Operation("GET", "/organizations", null), new String[] {}, null, null, Options.NONE, OrganizationPage.class);
        }

        /** Lists the organization of the key, which is the only one. Needs a key that can read. */
        public Answer<OrganizationPage> list(OrganizationsListQuery query) {
            return Api.this.one(new Operation("GET", "/organizations", null), new String[] {}, query, null, Options.NONE, OrganizationPage.class);
        }

        /** Lists the organization of the key, which is the only one. Needs a key that can read. */
        public Answer<OrganizationPage> list(Options options) {
            return Api.this.one(new Operation("GET", "/organizations", null), new String[] {}, null, null, options, OrganizationPage.class);
        }

        /** Lists the organization of the key, which is the only one. Needs a key that can read. */
        public Answer<OrganizationPage> list(OrganizationsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/organizations", null), new String[] {}, query, null, options, OrganizationPage.class);
        }

        /** Lists the organization of the key, which is the only one. Needs a key that can read. */
        public Iterable<Organization> all() {
            return Api.this.all(new Operation("GET", "/organizations", null), new String[] {}, null, Options.NONE, Organization.class);
        }

        /** Lists the organization of the key, which is the only one. Needs a key that can read. */
        public Iterable<Organization> all(OrganizationsListQuery query) {
            return Api.this.all(new Operation("GET", "/organizations", null), new String[] {}, query, Options.NONE, Organization.class);
        }

        /** Changes the name of the organization, or its settings one by one. Needs a key that can look after the organization. */
        public Answer<Organization> update(String organization, OrganizationFields body) {
            return Api.this.one(new Operation("PATCH", "/organizations/{organization}", "application/json"), new String[] {organization}, null, body, Options.NONE, Organization.class);
        }

        /** Changes the name of the organization, or its settings one by one. Needs a key that can look after the organization. */
        public Answer<Organization> update(String organization, OrganizationFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/organizations/{organization}", "application/json"), new String[] {organization}, null, body, options, Organization.class);
        }
    }

    public final class PicturesApi {

        /** Begins to draw a diagram as PNG, SVG or PDF. Needs a key that can read. */
        public Answer<Job> begin(String landscape, String diagram, NewPicture body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/diagrams/{diagram}/pictures", "application/json"), new String[] {landscape, diagram}, null, body, Options.NONE, Job.class);
        }

        /** Begins to draw a diagram as PNG, SVG or PDF. Needs a key that can read. */
        public Answer<Job> begin(String landscape, String diagram, NewPicture body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/diagrams/{diagram}/pictures", "application/json"), new String[] {landscape, diagram}, null, body, options, Job.class);
        }
    }

    public final class ReleasesApi {

        /** Tells that something was brought to an environment, or is about to be. Needs a key that can write. */
        public Answer<Release> create(String landscape, NewRelease body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/releases", "application/json"), new String[] {landscape}, null, body, Options.NONE, Release.class);
        }

        /** Tells that something was brought to an environment, or is about to be. Needs a key that can write. */
        public Answer<Release> create(String landscape, NewRelease body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/releases", "application/json"), new String[] {landscape}, null, body, options, Release.class);
        }

        /** Deletes a release, as if nobody had told of it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String release) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/releases/{release}", null), new String[] {landscape, release}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a release, as if nobody had told of it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String release, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/releases/{release}", null), new String[] {landscape, release}, null, null, options, Void.class);
        }

        /** Gives a release. Needs a key that can read. */
        public Answer<Release> get(String landscape, String release) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/releases/{release}", null), new String[] {landscape, release}, null, null, Options.NONE, Release.class);
        }

        /** Gives a release. Needs a key that can read. */
        public Answer<Release> get(String landscape, String release, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/releases/{release}", null), new String[] {landscape, release}, null, null, options, Release.class);
        }

        /** Lists what was brought where, the last one first. Needs a key that can read. */
        public Answer<ReleasePage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/releases", null), new String[] {landscape}, null, null, Options.NONE, ReleasePage.class);
        }

        /** Lists what was brought where, the last one first. Needs a key that can read. */
        public Answer<ReleasePage> list(String landscape, ReleasesListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/releases", null), new String[] {landscape}, query, null, Options.NONE, ReleasePage.class);
        }

        /** Lists what was brought where, the last one first. Needs a key that can read. */
        public Answer<ReleasePage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/releases", null), new String[] {landscape}, null, null, options, ReleasePage.class);
        }

        /** Lists what was brought where, the last one first. Needs a key that can read. */
        public Answer<ReleasePage> list(String landscape, ReleasesListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/releases", null), new String[] {landscape}, query, null, options, ReleasePage.class);
        }

        /** Lists what was brought where, the last one first. Needs a key that can read. */
        public Iterable<Release> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/releases", null), new String[] {landscape}, null, Options.NONE, Release.class);
        }

        /** Lists what was brought where, the last one first. Needs a key that can read. */
        public Iterable<Release> all(String landscape, ReleasesListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/releases", null), new String[] {landscape}, query, Options.NONE, Release.class);
        }

        /** Lists what's live of each thing in each environment. Needs a key that can read. */
        public Answer<LiveReleasePage> live(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/live-releases", null), new String[] {landscape}, null, null, Options.NONE, LiveReleasePage.class);
        }

        /** Lists what's live of each thing in each environment. Needs a key that can read. */
        public Answer<LiveReleasePage> live(String landscape, ReleasesLiveQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/live-releases", null), new String[] {landscape}, query, null, Options.NONE, LiveReleasePage.class);
        }

        /** Lists what's live of each thing in each environment. Needs a key that can read. */
        public Answer<LiveReleasePage> live(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/live-releases", null), new String[] {landscape}, null, null, options, LiveReleasePage.class);
        }

        /** Lists what's live of each thing in each environment. Needs a key that can read. */
        public Answer<LiveReleasePage> live(String landscape, ReleasesLiveQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/live-releases", null), new String[] {landscape}, query, null, options, LiveReleasePage.class);
        }

        /** Lists what's live of each thing in each environment. Needs a key that can read. */
        public Iterable<LiveRelease> liveAll(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/live-releases", null), new String[] {landscape}, null, Options.NONE, LiveRelease.class);
        }

        /** Lists what's live of each thing in each environment. Needs a key that can read. */
        public Iterable<LiveRelease> liveAll(String landscape, ReleasesLiveQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/live-releases", null), new String[] {landscape}, query, Options.NONE, LiveRelease.class);
        }

        /** Changes a release, such as from under way to live. Needs a key that can write. */
        public Answer<Release> update(String landscape, String release, ReleaseFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/releases/{release}", "application/json"), new String[] {landscape, release}, null, body, Options.NONE, Release.class);
        }

        /** Changes a release, such as from under way to live. Needs a key that can write. */
        public Answer<Release> update(String landscape, String release, ReleaseFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/releases/{release}", "application/json"), new String[] {landscape, release}, null, body, options, Release.class);
        }
    }

    public final class RepliesApi {

        /** Answers a comment. Who began it and who was mentioned hear of it. Needs a key that can write. */
        public Answer<Reply> create(String landscape, String comment, NewReply body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/comments/{comment}/replies", "application/json"), new String[] {landscape, comment}, null, body, Options.NONE, Reply.class);
        }

        /** Answers a comment. Who began it and who was mentioned hear of it. Needs a key that can write. */
        public Answer<Reply> create(String landscape, String comment, NewReply body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/comments/{comment}/replies", "application/json"), new String[] {landscape, comment}, null, body, options, Reply.class);
        }

        /** Deletes an answer. One of somebody else only with a key for admins. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String comment, String reply) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/comments/{comment}/replies/{reply}", null), new String[] {landscape, comment, reply}, null, null, Options.NONE, Void.class);
        }

        /** Deletes an answer. One of somebody else only with a key for admins. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String comment, String reply, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/comments/{comment}/replies/{reply}", null), new String[] {landscape, comment, reply}, null, null, options, Void.class);
        }

        /** Gives an answer. Needs a key that can read. */
        public Answer<Reply> get(String landscape, String comment, String reply) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/comments/{comment}/replies/{reply}", null), new String[] {landscape, comment, reply}, null, null, Options.NONE, Reply.class);
        }

        /** Gives an answer. Needs a key that can read. */
        public Answer<Reply> get(String landscape, String comment, String reply, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/comments/{comment}/replies/{reply}", null), new String[] {landscape, comment, reply}, null, null, options, Reply.class);
        }

        /** Lists the answers to a comment, the first one first. Needs a key that can read. */
        public Answer<ReplyPage> list(String landscape, String comment) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/comments/{comment}/replies", null), new String[] {landscape, comment}, null, null, Options.NONE, ReplyPage.class);
        }

        /** Lists the answers to a comment, the first one first. Needs a key that can read. */
        public Answer<ReplyPage> list(String landscape, String comment, RepliesListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/comments/{comment}/replies", null), new String[] {landscape, comment}, query, null, Options.NONE, ReplyPage.class);
        }

        /** Lists the answers to a comment, the first one first. Needs a key that can read. */
        public Answer<ReplyPage> list(String landscape, String comment, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/comments/{comment}/replies", null), new String[] {landscape, comment}, null, null, options, ReplyPage.class);
        }

        /** Lists the answers to a comment, the first one first. Needs a key that can read. */
        public Answer<ReplyPage> list(String landscape, String comment, RepliesListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/comments/{comment}/replies", null), new String[] {landscape, comment}, query, null, options, ReplyPage.class);
        }

        /** Lists the answers to a comment, the first one first. Needs a key that can read. */
        public Iterable<Reply> all(String landscape, String comment) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/comments/{comment}/replies", null), new String[] {landscape, comment}, null, Options.NONE, Reply.class);
        }

        /** Lists the answers to a comment, the first one first. Needs a key that can read. */
        public Iterable<Reply> all(String landscape, String comment, RepliesListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/comments/{comment}/replies", null), new String[] {landscape, comment}, query, Options.NONE, Reply.class);
        }

        /** Changes what an answer says, which only who gave it can. Needs a key that can write. */
        public Answer<Reply> update(String landscape, String comment, String reply, ReplyFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/comments/{comment}/replies/{reply}", "application/json"), new String[] {landscape, comment, reply}, null, body, Options.NONE, Reply.class);
        }

        /** Changes what an answer says, which only who gave it can. Needs a key that can write. */
        public Answer<Reply> update(String landscape, String comment, String reply, ReplyFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/comments/{comment}/replies/{reply}", "application/json"), new String[] {landscape, comment, reply}, null, body, options, Reply.class);
        }
    }

    public final class RepositoriesApi {

        /** Deletes a repository, and takes it off all that says it's in there. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String repository) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/repositories/{repository}", null), new String[] {landscape, repository}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a repository, and takes it off all that says it's in there. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String repository, RepositoriesDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/repositories/{repository}", null), new String[] {landscape, repository}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a repository, and takes it off all that says it's in there. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String repository, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/repositories/{repository}", null), new String[] {landscape, repository}, null, null, options, Void.class);
        }

        /** Deletes a repository, and takes it off all that says it's in there. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String repository, RepositoriesDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/repositories/{repository}", null), new String[] {landscape, repository}, query, null, options, Void.class);
        }

        /** Lists the repositories that things in a landscape are in, by name. Needs a key that can read. */
        public Answer<LandscapeRepositoryPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/repositories", null), new String[] {landscape}, null, null, Options.NONE, LandscapeRepositoryPage.class);
        }

        /** Lists the repositories that things in a landscape are in, by name. Needs a key that can read. */
        public Answer<LandscapeRepositoryPage> list(String landscape, RepositoriesListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/repositories", null), new String[] {landscape}, query, null, Options.NONE, LandscapeRepositoryPage.class);
        }

        /** Lists the repositories that things in a landscape are in, by name. Needs a key that can read. */
        public Answer<LandscapeRepositoryPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/repositories", null), new String[] {landscape}, null, null, options, LandscapeRepositoryPage.class);
        }

        /** Lists the repositories that things in a landscape are in, by name. Needs a key that can read. */
        public Answer<LandscapeRepositoryPage> list(String landscape, RepositoriesListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/repositories", null), new String[] {landscape}, query, null, options, LandscapeRepositoryPage.class);
        }

        /** Lists the repositories that things in a landscape are in, by name. Needs a key that can read. */
        public Iterable<LandscapeRepository> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/repositories", null), new String[] {landscape}, null, Options.NONE, LandscapeRepository.class);
        }

        /** Lists the repositories that things in a landscape are in, by name. Needs a key that can read. */
        public Iterable<LandscapeRepository> all(String landscape, RepositoriesListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/repositories", null), new String[] {landscape}, query, Options.NONE, LandscapeRepository.class);
        }

        /** Adds a repository, or changes the one with this id. Needs a key that can write. */
        public Answer<LandscapeRepository> put(String landscape, String repository, RepositoryFields body) {
            return Api.this.one(new Operation("PUT", "/landscapes/{landscape}/repositories/{repository}", "application/json"), new String[] {landscape, repository}, null, body, Options.NONE, LandscapeRepository.class);
        }

        /** Adds a repository, or changes the one with this id. Needs a key that can write. */
        public Answer<LandscapeRepository> put(String landscape, String repository, RepositoryFields body, RepositoriesPutQuery query) {
            return Api.this.one(new Operation("PUT", "/landscapes/{landscape}/repositories/{repository}", "application/json"), new String[] {landscape, repository}, query, body, Options.NONE, LandscapeRepository.class);
        }

        /** Adds a repository, or changes the one with this id. Needs a key that can write. */
        public Answer<LandscapeRepository> put(String landscape, String repository, RepositoryFields body, Options options) {
            return Api.this.one(new Operation("PUT", "/landscapes/{landscape}/repositories/{repository}", "application/json"), new String[] {landscape, repository}, null, body, options, LandscapeRepository.class);
        }

        /** Adds a repository, or changes the one with this id. Needs a key that can write. */
        public Answer<LandscapeRepository> put(String landscape, String repository, RepositoryFields body, RepositoriesPutQuery query, Options options) {
            return Api.this.one(new Operation("PUT", "/landscapes/{landscape}/repositories/{repository}", "application/json"), new String[] {landscape, repository}, query, body, options, LandscapeRepository.class);
        }
    }

    public final class RevertsApi {

        /** Goes back to a version with all of the landscape. How it is now is kept as a version first. Needs a key that can look after the organization. */
        public Answer<Revert> create(String landscape, NewRevert body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/reverts", "application/json"), new String[] {landscape}, null, body, Options.NONE, Revert.class);
        }

        /** Goes back to a version with all of the landscape. How it is now is kept as a version first. Needs a key that can look after the organization. */
        public Answer<Revert> create(String landscape, NewRevert body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/reverts", "application/json"), new String[] {landscape}, null, body, options, Revert.class);
        }

        /** Gives when somebody went back to a version, and why. Needs a key that can read. */
        public Answer<Revert> get(String landscape, String revert) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/reverts/{revert}", null), new String[] {landscape, revert}, null, null, Options.NONE, Revert.class);
        }

        /** Gives when somebody went back to a version, and why. Needs a key that can read. */
        public Answer<Revert> get(String landscape, String revert, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/reverts/{revert}", null), new String[] {landscape, revert}, null, null, options, Revert.class);
        }

        /** Lists when somebody went back to a version, and why. The latest is first. Needs a key that can read. */
        public Answer<RevertPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/reverts", null), new String[] {landscape}, null, null, Options.NONE, RevertPage.class);
        }

        /** Lists when somebody went back to a version, and why. The latest is first. Needs a key that can read. */
        public Answer<RevertPage> list(String landscape, RevertsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/reverts", null), new String[] {landscape}, query, null, Options.NONE, RevertPage.class);
        }

        /** Lists when somebody went back to a version, and why. The latest is first. Needs a key that can read. */
        public Answer<RevertPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/reverts", null), new String[] {landscape}, null, null, options, RevertPage.class);
        }

        /** Lists when somebody went back to a version, and why. The latest is first. Needs a key that can read. */
        public Answer<RevertPage> list(String landscape, RevertsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/reverts", null), new String[] {landscape}, query, null, options, RevertPage.class);
        }

        /** Lists when somebody went back to a version, and why. The latest is first. Needs a key that can read. */
        public Iterable<Revert> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/reverts", null), new String[] {landscape}, null, Options.NONE, Revert.class);
        }

        /** Lists when somebody went back to a version, and why. The latest is first. Needs a key that can read. */
        public Iterable<Revert> all(String landscape, RevertsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/reverts", null), new String[] {landscape}, query, Options.NONE, Revert.class);
        }
    }

    public final class ReviewRulesApi {

        /** Gives what a landscape asks for before anything changes in it. Only people who are admins decide that, in the app. Needs a key that can read. */
        public Answer<Rules> get(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/review-rules", null), new String[] {landscape}, null, null, Options.NONE, Rules.class);
        }

        /** Gives what a landscape asks for before anything changes in it. Only people who are admins decide that, in the app. Needs a key that can read. */
        public Answer<Rules> get(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/review-rules", null), new String[] {landscape}, null, null, options, Rules.class);
        }
    }

    public final class ReviewsApi {

        /** Says that a proposal is ready for review, and asks people to look at it. Needs a key that can write. */
        public Answer<Standing> ask(String landscape, String draft, ReviewFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/drafts/{draft}/review", "application/json"), new String[] {landscape, draft}, null, body, Options.NONE, Standing.class);
        }

        /** Says that a proposal is ready for review, and asks people to look at it. Needs a key that can write. */
        public Answer<Standing> ask(String landscape, String draft, ReviewFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/drafts/{draft}/review", "application/json"), new String[] {landscape, draft}, null, body, options, Standing.class);
        }

        /** Says something about a proposal, and whether it can be merged as it is. Needs a key that can write. */
        public Answer<Review> create(String landscape, String draft, SayReview body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/drafts/{draft}/reviews", "application/json"), new String[] {landscape, draft}, null, body, Options.NONE, Review.class);
        }

        /** Says something about a proposal, and whether it can be merged as it is. Needs a key that can write. */
        public Answer<Review> create(String landscape, String draft, SayReview body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/drafts/{draft}/reviews", "application/json"), new String[] {landscape, draft}, null, body, options, Review.class);
        }

        /** Lists what was said about a proposal, the first one first. Needs a key that can read. */
        public Answer<ReviewPage> list(String landscape, String draft) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts/{draft}/reviews", null), new String[] {landscape, draft}, null, null, Options.NONE, ReviewPage.class);
        }

        /** Lists what was said about a proposal, the first one first. Needs a key that can read. */
        public Answer<ReviewPage> list(String landscape, String draft, ReviewsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts/{draft}/reviews", null), new String[] {landscape, draft}, query, null, Options.NONE, ReviewPage.class);
        }

        /** Lists what was said about a proposal, the first one first. Needs a key that can read. */
        public Answer<ReviewPage> list(String landscape, String draft, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts/{draft}/reviews", null), new String[] {landscape, draft}, null, null, options, ReviewPage.class);
        }

        /** Lists what was said about a proposal, the first one first. Needs a key that can read. */
        public Answer<ReviewPage> list(String landscape, String draft, ReviewsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts/{draft}/reviews", null), new String[] {landscape, draft}, query, null, options, ReviewPage.class);
        }

        /** Lists what was said about a proposal, the first one first. Needs a key that can read. */
        public Iterable<Review> all(String landscape, String draft) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/drafts/{draft}/reviews", null), new String[] {landscape, draft}, null, Options.NONE, Review.class);
        }

        /** Lists what was said about a proposal, the first one first. Needs a key that can read. */
        public Iterable<Review> all(String landscape, String draft, ReviewsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/drafts/{draft}/reviews", null), new String[] {landscape, draft}, query, Options.NONE, Review.class);
        }

        /** Gives how it stands with a proposal: its state, who's asked, and what's still missing. Needs a key that can read. */
        public Answer<Standing> state(String landscape, String draft) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts/{draft}/review", null), new String[] {landscape, draft}, null, null, Options.NONE, Standing.class);
        }

        /** Gives how it stands with a proposal: its state, who's asked, and what's still missing. Needs a key that can read. */
        public Answer<Standing> state(String landscape, String draft, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts/{draft}/review", null), new String[] {landscape, draft}, null, null, options, Standing.class);
        }
    }

    public final class RulesApi {

        /** Adds a rule. Needs a key that can write. */
        public Answer<LandscapeRule> create(String landscape, NewRule body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/rules", "application/json"), new String[] {landscape}, null, body, Options.NONE, LandscapeRule.class);
        }

        /** Adds a rule. Needs a key that can write. */
        public Answer<LandscapeRule> create(String landscape, NewRule body, RulesCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/rules", "application/json"), new String[] {landscape}, query, body, Options.NONE, LandscapeRule.class);
        }

        /** Adds a rule. Needs a key that can write. */
        public Answer<LandscapeRule> create(String landscape, NewRule body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/rules", "application/json"), new String[] {landscape}, null, body, options, LandscapeRule.class);
        }

        /** Adds a rule. Needs a key that can write. */
        public Answer<LandscapeRule> create(String landscape, NewRule body, RulesCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/rules", "application/json"), new String[] {landscape}, query, body, options, LandscapeRule.class);
        }

        /** Deletes a rule. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String rule) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/rules/{rule}", null), new String[] {landscape, rule}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a rule. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String rule, RulesDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/rules/{rule}", null), new String[] {landscape, rule}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a rule. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String rule, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/rules/{rule}", null), new String[] {landscape, rule}, null, null, options, Void.class);
        }

        /** Deletes a rule. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String rule, RulesDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/rules/{rule}", null), new String[] {landscape, rule}, query, null, options, Void.class);
        }

        /** Gives a rule. Needs a key that can read. */
        public Answer<LandscapeRule> get(String landscape, String rule) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/rules/{rule}", null), new String[] {landscape, rule}, null, null, Options.NONE, LandscapeRule.class);
        }

        /** Gives a rule. Needs a key that can read. */
        public Answer<LandscapeRule> get(String landscape, String rule, RulesGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/rules/{rule}", null), new String[] {landscape, rule}, query, null, Options.NONE, LandscapeRule.class);
        }

        /** Gives a rule. Needs a key that can read. */
        public Answer<LandscapeRule> get(String landscape, String rule, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/rules/{rule}", null), new String[] {landscape, rule}, null, null, options, LandscapeRule.class);
        }

        /** Gives a rule. Needs a key that can read. */
        public Answer<LandscapeRule> get(String landscape, String rule, RulesGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/rules/{rule}", null), new String[] {landscape, rule}, query, null, options, LandscapeRule.class);
        }

        /** Lists the rules of a landscape in their order. Needs a key that can read. */
        public Answer<LandscapeRulePage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/rules", null), new String[] {landscape}, null, null, Options.NONE, LandscapeRulePage.class);
        }

        /** Lists the rules of a landscape in their order. Needs a key that can read. */
        public Answer<LandscapeRulePage> list(String landscape, RulesListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/rules", null), new String[] {landscape}, query, null, Options.NONE, LandscapeRulePage.class);
        }

        /** Lists the rules of a landscape in their order. Needs a key that can read. */
        public Answer<LandscapeRulePage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/rules", null), new String[] {landscape}, null, null, options, LandscapeRulePage.class);
        }

        /** Lists the rules of a landscape in their order. Needs a key that can read. */
        public Answer<LandscapeRulePage> list(String landscape, RulesListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/rules", null), new String[] {landscape}, query, null, options, LandscapeRulePage.class);
        }

        /** Lists the rules of a landscape in their order. Needs a key that can read. */
        public Iterable<LandscapeRule> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/rules", null), new String[] {landscape}, null, Options.NONE, LandscapeRule.class);
        }

        /** Lists the rules of a landscape in their order. Needs a key that can read. */
        public Iterable<LandscapeRule> all(String landscape, RulesListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/rules", null), new String[] {landscape}, query, Options.NONE, LandscapeRule.class);
        }

        /** Changes some fields of a rule. Needs a key that can write. */
        public Answer<LandscapeRule> update(String landscape, String rule, RuleFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/rules/{rule}", "application/json"), new String[] {landscape, rule}, null, body, Options.NONE, LandscapeRule.class);
        }

        /** Changes some fields of a rule. Needs a key that can write. */
        public Answer<LandscapeRule> update(String landscape, String rule, RuleFields body, RulesUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/rules/{rule}", "application/json"), new String[] {landscape, rule}, query, body, Options.NONE, LandscapeRule.class);
        }

        /** Changes some fields of a rule. Needs a key that can write. */
        public Answer<LandscapeRule> update(String landscape, String rule, RuleFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/rules/{rule}", "application/json"), new String[] {landscape, rule}, null, body, options, LandscapeRule.class);
        }

        /** Changes some fields of a rule. Needs a key that can write. */
        public Answer<LandscapeRule> update(String landscape, String rule, RuleFields body, RulesUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/rules/{rule}", "application/json"), new String[] {landscape, rule}, query, body, options, LandscapeRule.class);
        }
    }

    public final class RunsApi {

        /** Holds what runs against an environment: what's only there, only in the model, or different. Needs a key that can read. */
        public Answer<RunsAgainstModel> against(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/runs/against", null), new String[] {landscape}, null, null, Options.NONE, RunsAgainstModel.class);
        }

        /** Holds what runs against an environment: what's only there, only in the model, or different. Needs a key that can read. */
        public Answer<RunsAgainstModel> against(String landscape, RunsAgainstQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/runs/against", null), new String[] {landscape}, query, null, Options.NONE, RunsAgainstModel.class);
        }

        /** Holds what runs against an environment: what's only there, only in the model, or different. Needs a key that can read. */
        public Answer<RunsAgainstModel> against(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/runs/against", null), new String[] {landscape}, null, null, options, RunsAgainstModel.class);
        }

        /** Holds what runs against an environment: what's only there, only in the model, or different. Needs a key that can read. */
        public Answer<RunsAgainstModel> against(String landscape, RunsAgainstQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/runs/against", null), new String[] {landscape}, query, null, options, RunsAgainstModel.class);
        }

        /** Forgets what was found in a cluster. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String look) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/runs/{look}", null), new String[] {landscape, look}, null, null, Options.NONE, Void.class);
        }

        /** Forgets what was found in a cluster. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String look, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/runs/{look}", null), new String[] {landscape, look}, null, null, options, Void.class);
        }

        /** Lists what was found running, one for each cluster in an environment. Needs a key that can read. */
        public Answer<ClusterLookPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/runs", null), new String[] {landscape}, null, null, Options.NONE, ClusterLookPage.class);
        }

        /** Lists what was found running, one for each cluster in an environment. Needs a key that can read. */
        public Answer<ClusterLookPage> list(String landscape, RunsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/runs", null), new String[] {landscape}, query, null, Options.NONE, ClusterLookPage.class);
        }

        /** Lists what was found running, one for each cluster in an environment. Needs a key that can read. */
        public Answer<ClusterLookPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/runs", null), new String[] {landscape}, null, null, options, ClusterLookPage.class);
        }

        /** Lists what was found running, one for each cluster in an environment. Needs a key that can read. */
        public Answer<ClusterLookPage> list(String landscape, RunsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/runs", null), new String[] {landscape}, query, null, options, ClusterLookPage.class);
        }

        /** Lists what was found running, one for each cluster in an environment. Needs a key that can read. */
        public Iterable<ClusterLook> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/runs", null), new String[] {landscape}, null, Options.NONE, ClusterLook.class);
        }

        /** Lists what was found running, one for each cluster in an environment. Needs a key that can read. */
        public Iterable<ClusterLook> all(String landscape, RunsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/runs", null), new String[] {landscape}, query, Options.NONE, ClusterLook.class);
        }

        /** Tells what runs in a cluster. What it told before is replaced. Needs a key that can write. */
        public Answer<ClusterLook> tell(String landscape, NewClusterLook body) {
            return Api.this.one(new Operation("PUT", "/landscapes/{landscape}/runs", "application/json"), new String[] {landscape}, null, body, Options.NONE, ClusterLook.class);
        }

        /** Tells what runs in a cluster. What it told before is replaced. Needs a key that can write. */
        public Answer<ClusterLook> tell(String landscape, NewClusterLook body, Options options) {
            return Api.this.one(new Operation("PUT", "/landscapes/{landscape}/runs", "application/json"), new String[] {landscape}, null, body, options, ClusterLook.class);
        }
    }

    public final class SearchApi {

        /** Finds things by name in all landscapes that the key is for, the best first. Needs a key that can read. */
        public Answer<HitPage> all() {
            return Api.this.one(new Operation("GET", "/search", null), new String[] {}, null, null, Options.NONE, HitPage.class);
        }

        /** Finds things by name in all landscapes that the key is for, the best first. Needs a key that can read. */
        public Answer<HitPage> all(SearchAllQuery query) {
            return Api.this.one(new Operation("GET", "/search", null), new String[] {}, query, null, Options.NONE, HitPage.class);
        }

        /** Finds things by name in all landscapes that the key is for, the best first. Needs a key that can read. */
        public Answer<HitPage> all(Options options) {
            return Api.this.one(new Operation("GET", "/search", null), new String[] {}, null, null, options, HitPage.class);
        }

        /** Finds things by name in all landscapes that the key is for, the best first. Needs a key that can read. */
        public Answer<HitPage> all(SearchAllQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/search", null), new String[] {}, query, null, options, HitPage.class);
        }

        /** Finds things by name in all landscapes that the key is for, the best first. Needs a key that can read. */
        public Iterable<Hit> allAll() {
            return Api.this.all(new Operation("GET", "/search", null), new String[] {}, null, Options.NONE, Hit.class);
        }

        /** Finds things by name in all landscapes that the key is for, the best first. Needs a key that can read. */
        public Iterable<Hit> allAll(SearchAllQuery query) {
            return Api.this.all(new Operation("GET", "/search", null), new String[] {}, query, Options.NONE, Hit.class);
        }

        /** Finds things in a landscape by name, the best first. Needs a key that can read. */
        public Answer<HitPage> landscape(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/search", null), new String[] {landscape}, null, null, Options.NONE, HitPage.class);
        }

        /** Finds things in a landscape by name, the best first. Needs a key that can read. */
        public Answer<HitPage> landscape(String landscape, SearchLandscapeQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/search", null), new String[] {landscape}, query, null, Options.NONE, HitPage.class);
        }

        /** Finds things in a landscape by name, the best first. Needs a key that can read. */
        public Answer<HitPage> landscape(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/search", null), new String[] {landscape}, null, null, options, HitPage.class);
        }

        /** Finds things in a landscape by name, the best first. Needs a key that can read. */
        public Answer<HitPage> landscape(String landscape, SearchLandscapeQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/search", null), new String[] {landscape}, query, null, options, HitPage.class);
        }

        /** Finds things in a landscape by name, the best first. Needs a key that can read. */
        public Iterable<Hit> landscapeAll(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/search", null), new String[] {landscape}, null, Options.NONE, Hit.class);
        }

        /** Finds things in a landscape by name, the best first. Needs a key that can read. */
        public Iterable<Hit> landscapeAll(String landscape, SearchLandscapeQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/search", null), new String[] {landscape}, query, Options.NONE, Hit.class);
        }
    }

    public final class StatisticsApi {

        /** Lists the records that were changed, those with the most changes first. Needs a key that can read. */
        public Answer<EntityPage> byEntity(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/statistics/by-entity", null), new String[] {landscape}, null, null, Options.NONE, EntityPage.class);
        }

        /** Lists the records that were changed, those with the most changes first. Needs a key that can read. */
        public Answer<EntityPage> byEntity(String landscape, StatisticsByEntityQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/statistics/by-entity", null), new String[] {landscape}, query, null, Options.NONE, EntityPage.class);
        }

        /** Lists the records that were changed, those with the most changes first. Needs a key that can read. */
        public Answer<EntityPage> byEntity(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/statistics/by-entity", null), new String[] {landscape}, null, null, options, EntityPage.class);
        }

        /** Lists the records that were changed, those with the most changes first. Needs a key that can read. */
        public Answer<EntityPage> byEntity(String landscape, StatisticsByEntityQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/statistics/by-entity", null), new String[] {landscape}, query, null, options, EntityPage.class);
        }

        /** Lists the records that were changed, those with the most changes first. Needs a key that can read. */
        public Iterable<Entity> byEntityAll(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/statistics/by-entity", null), new String[] {landscape}, null, Options.NONE, Entity.class);
        }

        /** Lists the records that were changed, those with the most changes first. Needs a key that can read. */
        public Iterable<Entity> byEntityAll(String landscape, StatisticsByEntityQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/statistics/by-entity", null), new String[] {landscape}, query, Options.NONE, Entity.class);
        }

        /** Counts what was done to a landscape by what kind of deed it was, and by kind of record. Needs a key that can read. */
        public Answer<ByType> byType(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/statistics/by-type", null), new String[] {landscape}, null, null, Options.NONE, ByType.class);
        }

        /** Counts what was done to a landscape by what kind of deed it was, and by kind of record. Needs a key that can read. */
        public Answer<ByType> byType(String landscape, StatisticsByTypeQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/statistics/by-type", null), new String[] {landscape}, query, null, Options.NONE, ByType.class);
        }

        /** Counts what was done to a landscape by what kind of deed it was, and by kind of record. Needs a key that can read. */
        public Answer<ByType> byType(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/statistics/by-type", null), new String[] {landscape}, null, null, options, ByType.class);
        }

        /** Counts what was done to a landscape by what kind of deed it was, and by kind of record. Needs a key that can read. */
        public Answer<ByType> byType(String landscape, StatisticsByTypeQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/statistics/by-type", null), new String[] {landscape}, query, null, options, ByType.class);
        }
    }

    public final class TagGroupsApi {

        /** Adds a group of tags. Needs a key that can write. */
        public Answer<TagGroup> create(String landscape, NewTagGroup body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/tag-groups", "application/json"), new String[] {landscape}, null, body, Options.NONE, TagGroup.class);
        }

        /** Adds a group of tags. Needs a key that can write. */
        public Answer<TagGroup> create(String landscape, NewTagGroup body, TagGroupsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/tag-groups", "application/json"), new String[] {landscape}, query, body, Options.NONE, TagGroup.class);
        }

        /** Adds a group of tags. Needs a key that can write. */
        public Answer<TagGroup> create(String landscape, NewTagGroup body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/tag-groups", "application/json"), new String[] {landscape}, null, body, options, TagGroup.class);
        }

        /** Adds a group of tags. Needs a key that can write. */
        public Answer<TagGroup> create(String landscape, NewTagGroup body, TagGroupsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/tag-groups", "application/json"), new String[] {landscape}, query, body, options, TagGroup.class);
        }

        /** Deletes a group with its tags. What had them stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String group) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/tag-groups/{group}", null), new String[] {landscape, group}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a group with its tags. What had them stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String group, TagGroupsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/tag-groups/{group}", null), new String[] {landscape, group}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a group with its tags. What had them stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String group, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/tag-groups/{group}", null), new String[] {landscape, group}, null, null, options, Void.class);
        }

        /** Deletes a group with its tags. What had them stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String group, TagGroupsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/tag-groups/{group}", null), new String[] {landscape, group}, query, null, options, Void.class);
        }

        /** Gives a group of tags. Needs a key that can read. */
        public Answer<TagGroup> get(String landscape, String group) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tag-groups/{group}", null), new String[] {landscape, group}, null, null, Options.NONE, TagGroup.class);
        }

        /** Gives a group of tags. Needs a key that can read. */
        public Answer<TagGroup> get(String landscape, String group, TagGroupsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tag-groups/{group}", null), new String[] {landscape, group}, query, null, Options.NONE, TagGroup.class);
        }

        /** Gives a group of tags. Needs a key that can read. */
        public Answer<TagGroup> get(String landscape, String group, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tag-groups/{group}", null), new String[] {landscape, group}, null, null, options, TagGroup.class);
        }

        /** Gives a group of tags. Needs a key that can read. */
        public Answer<TagGroup> get(String landscape, String group, TagGroupsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tag-groups/{group}", null), new String[] {landscape, group}, query, null, options, TagGroup.class);
        }

        /** Lists the groups of tags by name. Needs a key that can read. */
        public Answer<TagGroupPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tag-groups", null), new String[] {landscape}, null, null, Options.NONE, TagGroupPage.class);
        }

        /** Lists the groups of tags by name. Needs a key that can read. */
        public Answer<TagGroupPage> list(String landscape, TagGroupsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tag-groups", null), new String[] {landscape}, query, null, Options.NONE, TagGroupPage.class);
        }

        /** Lists the groups of tags by name. Needs a key that can read. */
        public Answer<TagGroupPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tag-groups", null), new String[] {landscape}, null, null, options, TagGroupPage.class);
        }

        /** Lists the groups of tags by name. Needs a key that can read. */
        public Answer<TagGroupPage> list(String landscape, TagGroupsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tag-groups", null), new String[] {landscape}, query, null, options, TagGroupPage.class);
        }

        /** Lists the groups of tags by name. Needs a key that can read. */
        public Iterable<TagGroup> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/tag-groups", null), new String[] {landscape}, null, Options.NONE, TagGroup.class);
        }

        /** Lists the groups of tags by name. Needs a key that can read. */
        public Iterable<TagGroup> all(String landscape, TagGroupsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/tag-groups", null), new String[] {landscape}, query, Options.NONE, TagGroup.class);
        }

        /** Changes some fields of a group of tags. Needs a key that can write. */
        public Answer<TagGroup> update(String landscape, String group, TagGroupFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/tag-groups/{group}", "application/json"), new String[] {landscape, group}, null, body, Options.NONE, TagGroup.class);
        }

        /** Changes some fields of a group of tags. Needs a key that can write. */
        public Answer<TagGroup> update(String landscape, String group, TagGroupFields body, TagGroupsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/tag-groups/{group}", "application/json"), new String[] {landscape, group}, query, body, Options.NONE, TagGroup.class);
        }

        /** Changes some fields of a group of tags. Needs a key that can write. */
        public Answer<TagGroup> update(String landscape, String group, TagGroupFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/tag-groups/{group}", "application/json"), new String[] {landscape, group}, null, body, options, TagGroup.class);
        }

        /** Changes some fields of a group of tags. Needs a key that can write. */
        public Answer<TagGroup> update(String landscape, String group, TagGroupFields body, TagGroupsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/tag-groups/{group}", "application/json"), new String[] {landscape, group}, query, body, options, TagGroup.class);
        }
    }

    public final class TagsApi {

        /** Adds a tag to a group. Needs a key that can write. */
        public Answer<Tag> create(String landscape, NewTag body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/tags", "application/json"), new String[] {landscape}, null, body, Options.NONE, Tag.class);
        }

        /** Adds a tag to a group. Needs a key that can write. */
        public Answer<Tag> create(String landscape, NewTag body, TagsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/tags", "application/json"), new String[] {landscape}, query, body, Options.NONE, Tag.class);
        }

        /** Adds a tag to a group. Needs a key that can write. */
        public Answer<Tag> create(String landscape, NewTag body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/tags", "application/json"), new String[] {landscape}, null, body, options, Tag.class);
        }

        /** Adds a tag to a group. Needs a key that can write. */
        public Answer<Tag> create(String landscape, NewTag body, TagsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/tags", "application/json"), new String[] {landscape}, query, body, options, Tag.class);
        }

        /** Deletes a tag. What had it stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String tag) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/tags/{tag}", null), new String[] {landscape, tag}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a tag. What had it stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String tag, TagsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/tags/{tag}", null), new String[] {landscape, tag}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a tag. What had it stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String tag, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/tags/{tag}", null), new String[] {landscape, tag}, null, null, options, Void.class);
        }

        /** Deletes a tag. What had it stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String tag, TagsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/tags/{tag}", null), new String[] {landscape, tag}, query, null, options, Void.class);
        }

        /** Gives a tag. Needs a key that can read. */
        public Answer<Tag> get(String landscape, String tag) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tags/{tag}", null), new String[] {landscape, tag}, null, null, Options.NONE, Tag.class);
        }

        /** Gives a tag. Needs a key that can read. */
        public Answer<Tag> get(String landscape, String tag, TagsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tags/{tag}", null), new String[] {landscape, tag}, query, null, Options.NONE, Tag.class);
        }

        /** Gives a tag. Needs a key that can read. */
        public Answer<Tag> get(String landscape, String tag, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tags/{tag}", null), new String[] {landscape, tag}, null, null, options, Tag.class);
        }

        /** Gives a tag. Needs a key that can read. */
        public Answer<Tag> get(String landscape, String tag, TagsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tags/{tag}", null), new String[] {landscape, tag}, query, null, options, Tag.class);
        }

        /** Lists tags by name. Needs a key that can read. */
        public Answer<TagPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tags", null), new String[] {landscape}, null, null, Options.NONE, TagPage.class);
        }

        /** Lists tags by name. Needs a key that can read. */
        public Answer<TagPage> list(String landscape, TagsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tags", null), new String[] {landscape}, query, null, Options.NONE, TagPage.class);
        }

        /** Lists tags by name. Needs a key that can read. */
        public Answer<TagPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tags", null), new String[] {landscape}, null, null, options, TagPage.class);
        }

        /** Lists tags by name. Needs a key that can read. */
        public Answer<TagPage> list(String landscape, TagsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tags", null), new String[] {landscape}, query, null, options, TagPage.class);
        }

        /** Lists tags by name. Needs a key that can read. */
        public Iterable<Tag> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/tags", null), new String[] {landscape}, null, Options.NONE, Tag.class);
        }

        /** Lists tags by name. Needs a key that can read. */
        public Iterable<Tag> all(String landscape, TagsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/tags", null), new String[] {landscape}, query, Options.NONE, Tag.class);
        }

        /** Changes some fields of a tag, or puts it into another group. Needs a key that can write. */
        public Answer<Tag> update(String landscape, String tag, TagFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/tags/{tag}", "application/json"), new String[] {landscape, tag}, null, body, Options.NONE, Tag.class);
        }

        /** Changes some fields of a tag, or puts it into another group. Needs a key that can write. */
        public Answer<Tag> update(String landscape, String tag, TagFields body, TagsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/tags/{tag}", "application/json"), new String[] {landscape, tag}, query, body, Options.NONE, Tag.class);
        }

        /** Changes some fields of a tag, or puts it into another group. Needs a key that can write. */
        public Answer<Tag> update(String landscape, String tag, TagFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/tags/{tag}", "application/json"), new String[] {landscape, tag}, null, body, options, Tag.class);
        }

        /** Changes some fields of a tag, or puts it into another group. Needs a key that can write. */
        public Answer<Tag> update(String landscape, String tag, TagFields body, TagsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/tags/{tag}", "application/json"), new String[] {landscape, tag}, query, body, options, Tag.class);
        }
    }

    public final class TasksApi {

        /** Lists comments that somebody has something to do about, by their day. They're changed as comments. Needs a key that can read. */
        public Answer<TaskInfoPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tasks", null), new String[] {landscape}, null, null, Options.NONE, TaskInfoPage.class);
        }

        /** Lists comments that somebody has something to do about, by their day. They're changed as comments. Needs a key that can read. */
        public Answer<TaskInfoPage> list(String landscape, TasksListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tasks", null), new String[] {landscape}, query, null, Options.NONE, TaskInfoPage.class);
        }

        /** Lists comments that somebody has something to do about, by their day. They're changed as comments. Needs a key that can read. */
        public Answer<TaskInfoPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tasks", null), new String[] {landscape}, null, null, options, TaskInfoPage.class);
        }

        /** Lists comments that somebody has something to do about, by their day. They're changed as comments. Needs a key that can read. */
        public Answer<TaskInfoPage> list(String landscape, TasksListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tasks", null), new String[] {landscape}, query, null, options, TaskInfoPage.class);
        }

        /** Lists comments that somebody has something to do about, by their day. They're changed as comments. Needs a key that can read. */
        public Iterable<TaskInfo> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/tasks", null), new String[] {landscape}, null, Options.NONE, TaskInfo.class);
        }

        /** Lists comments that somebody has something to do about, by their day. They're changed as comments. Needs a key that can read. */
        public Iterable<TaskInfo> all(String landscape, TasksListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/tasks", null), new String[] {landscape}, query, Options.NONE, TaskInfo.class);
        }
    }

    public final class TeamsApi {

        /** Puts somebody into a team. Needs a key that can look after the organization. */
        public Answer<TeamInfo> addMember(String organization, String team, String user) {
            return Api.this.one(new Operation("PUT", "/organizations/{organization}/teams/{team}/members/{user}", null), new String[] {organization, team, user}, null, null, Options.NONE, TeamInfo.class);
        }

        /** Puts somebody into a team. Needs a key that can look after the organization. */
        public Answer<TeamInfo> addMember(String organization, String team, String user, Options options) {
            return Api.this.one(new Operation("PUT", "/organizations/{organization}/teams/{team}/members/{user}", null), new String[] {organization, team, user}, null, null, options, TeamInfo.class);
        }

        /** Adds a team. Needs a key that can look after the organization. */
        public Answer<TeamInfo> create(String organization, TeamFields body) {
            return Api.this.one(new Operation("POST", "/organizations/{organization}/teams", "application/json"), new String[] {organization}, null, body, Options.NONE, TeamInfo.class);
        }

        /** Adds a team. Needs a key that can look after the organization. */
        public Answer<TeamInfo> create(String organization, TeamFields body, Options options) {
            return Api.this.one(new Operation("POST", "/organizations/{organization}/teams", "application/json"), new String[] {organization}, null, body, options, TeamInfo.class);
        }

        /** Deletes a team. What it owns can go to another one. Needs a key that can look after the organization. */
        public Answer<Void> delete(String organization, String team) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/teams/{team}", null), new String[] {organization, team}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a team. What it owns can go to another one. Needs a key that can look after the organization. */
        public Answer<Void> delete(String organization, String team, TeamsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/teams/{team}", null), new String[] {organization, team}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a team. What it owns can go to another one. Needs a key that can look after the organization. */
        public Answer<Void> delete(String organization, String team, Options options) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/teams/{team}", null), new String[] {organization, team}, null, null, options, Void.class);
        }

        /** Deletes a team. What it owns can go to another one. Needs a key that can look after the organization. */
        public Answer<Void> delete(String organization, String team, TeamsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/teams/{team}", null), new String[] {organization, team}, query, null, options, Void.class);
        }

        /** Gives a team, with who's in it. Needs a key that can read. */
        public Answer<TeamInfo> get(String organization, String team) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}", null), new String[] {organization, team}, null, null, Options.NONE, TeamInfo.class);
        }

        /** Gives a team, with who's in it. Needs a key that can read. */
        public Answer<TeamInfo> get(String organization, String team, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}", null), new String[] {organization, team}, null, null, options, TeamInfo.class);
        }

        /** Lists the landscapes where a team owns something, by name. Only those that the key is for. Needs a key that can read. */
        public Answer<OwnedLandscapePage> landscapes(String organization, String team) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}/landscapes", null), new String[] {organization, team}, null, null, Options.NONE, OwnedLandscapePage.class);
        }

        /** Lists the landscapes where a team owns something, by name. Only those that the key is for. Needs a key that can read. */
        public Answer<OwnedLandscapePage> landscapes(String organization, String team, TeamsLandscapesQuery query) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}/landscapes", null), new String[] {organization, team}, query, null, Options.NONE, OwnedLandscapePage.class);
        }

        /** Lists the landscapes where a team owns something, by name. Only those that the key is for. Needs a key that can read. */
        public Answer<OwnedLandscapePage> landscapes(String organization, String team, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}/landscapes", null), new String[] {organization, team}, null, null, options, OwnedLandscapePage.class);
        }

        /** Lists the landscapes where a team owns something, by name. Only those that the key is for. Needs a key that can read. */
        public Answer<OwnedLandscapePage> landscapes(String organization, String team, TeamsLandscapesQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}/landscapes", null), new String[] {organization, team}, query, null, options, OwnedLandscapePage.class);
        }

        /** Lists the landscapes where a team owns something, by name. Only those that the key is for. Needs a key that can read. */
        public Iterable<OwnedLandscape> landscapesAll(String organization, String team) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/teams/{team}/landscapes", null), new String[] {organization, team}, null, Options.NONE, OwnedLandscape.class);
        }

        /** Lists the landscapes where a team owns something, by name. Only those that the key is for. Needs a key that can read. */
        public Iterable<OwnedLandscape> landscapesAll(String organization, String team, TeamsLandscapesQuery query) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/teams/{team}/landscapes", null), new String[] {organization, team}, query, Options.NONE, OwnedLandscape.class);
        }

        /** Lists the teams by name, with who's in them. Needs a key that can read. */
        public Answer<TeamInfoPage> list(String organization) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams", null), new String[] {organization}, null, null, Options.NONE, TeamInfoPage.class);
        }

        /** Lists the teams by name, with who's in them. Needs a key that can read. */
        public Answer<TeamInfoPage> list(String organization, TeamsListQuery query) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams", null), new String[] {organization}, query, null, Options.NONE, TeamInfoPage.class);
        }

        /** Lists the teams by name, with who's in them. Needs a key that can read. */
        public Answer<TeamInfoPage> list(String organization, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams", null), new String[] {organization}, null, null, options, TeamInfoPage.class);
        }

        /** Lists the teams by name, with who's in them. Needs a key that can read. */
        public Answer<TeamInfoPage> list(String organization, TeamsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams", null), new String[] {organization}, query, null, options, TeamInfoPage.class);
        }

        /** Lists the teams by name, with who's in them. Needs a key that can read. */
        public Iterable<TeamInfo> all(String organization) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/teams", null), new String[] {organization}, null, Options.NONE, TeamInfo.class);
        }

        /** Lists the teams by name, with who's in them. Needs a key that can read. */
        public Iterable<TeamInfo> all(String organization, TeamsListQuery query) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/teams", null), new String[] {organization}, query, Options.NONE, TeamInfo.class);
        }

        /** Lists the objects that a team owns, by name. Only those in landscapes that the key is for. Needs a key that can read. */
        public Answer<OwnedObjectPage> objects(String organization, String team) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}/objects", null), new String[] {organization, team}, null, null, Options.NONE, OwnedObjectPage.class);
        }

        /** Lists the objects that a team owns, by name. Only those in landscapes that the key is for. Needs a key that can read. */
        public Answer<OwnedObjectPage> objects(String organization, String team, TeamsObjectsQuery query) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}/objects", null), new String[] {organization, team}, query, null, Options.NONE, OwnedObjectPage.class);
        }

        /** Lists the objects that a team owns, by name. Only those in landscapes that the key is for. Needs a key that can read. */
        public Answer<OwnedObjectPage> objects(String organization, String team, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}/objects", null), new String[] {organization, team}, null, null, options, OwnedObjectPage.class);
        }

        /** Lists the objects that a team owns, by name. Only those in landscapes that the key is for. Needs a key that can read. */
        public Answer<OwnedObjectPage> objects(String organization, String team, TeamsObjectsQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}/objects", null), new String[] {organization, team}, query, null, options, OwnedObjectPage.class);
        }

        /** Lists the objects that a team owns, by name. Only those in landscapes that the key is for. Needs a key that can read. */
        public Iterable<OwnedObject> objectsAll(String organization, String team) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/teams/{team}/objects", null), new String[] {organization, team}, null, Options.NONE, OwnedObject.class);
        }

        /** Lists the objects that a team owns, by name. Only those in landscapes that the key is for. Needs a key that can read. */
        public Iterable<OwnedObject> objectsAll(String organization, String team, TeamsObjectsQuery query) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/teams/{team}/objects", null), new String[] {organization, team}, query, Options.NONE, OwnedObject.class);
        }

        /** Takes somebody out of a team. Needs a key that can look after the organization. */
        public Answer<TeamInfo> removeMember(String organization, String team, String user) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/teams/{team}/members/{user}", null), new String[] {organization, team, user}, null, null, Options.NONE, TeamInfo.class);
        }

        /** Takes somebody out of a team. Needs a key that can look after the organization. */
        public Answer<TeamInfo> removeMember(String organization, String team, String user, Options options) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/teams/{team}/members/{user}", null), new String[] {organization, team, user}, null, null, options, TeamInfo.class);
        }

        /** Changes some fields of a team, in all landscapes that know it. Needs a key that can look after the organization. */
        public Answer<TeamInfo> update(String organization, String team, TeamFields body) {
            return Api.this.one(new Operation("PATCH", "/organizations/{organization}/teams/{team}", "application/json"), new String[] {organization, team}, null, body, Options.NONE, TeamInfo.class);
        }

        /** Changes some fields of a team, in all landscapes that know it. Needs a key that can look after the organization. */
        public Answer<TeamInfo> update(String organization, String team, TeamFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/organizations/{organization}/teams/{team}", "application/json"), new String[] {organization, team}, null, body, options, TeamInfo.class);
        }
    }

    public final class TechnologiesApi {

        /** Adds a technology that only the organization has. Needs a key that can look after the organization. */
        public Answer<OrganizationTechnology> create(String organization, NewOrganizationTechnology body) {
            return Api.this.one(new Operation("POST", "/organizations/{organization}/technologies", "application/json"), new String[] {organization}, null, body, Options.NONE, OrganizationTechnology.class);
        }

        /** Adds a technology that only the organization has. Needs a key that can look after the organization. */
        public Answer<OrganizationTechnology> create(String organization, NewOrganizationTechnology body, Options options) {
            return Api.this.one(new Operation("POST", "/organizations/{organization}/technologies", "application/json"), new String[] {organization}, null, body, options, OrganizationTechnology.class);
        }

        /** Takes a technology out of the list. Landscapes that have it keep it. Needs a key that can look after the organization. */
        public Answer<Void> delete(String organization, String technology) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/technologies/{technology}", null), new String[] {organization, technology}, null, null, Options.NONE, Void.class);
        }

        /** Takes a technology out of the list. Landscapes that have it keep it. Needs a key that can look after the organization. */
        public Answer<Void> delete(String organization, String technology, Options options) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/technologies/{technology}", null), new String[] {organization, technology}, null, null, options, Void.class);
        }

        /** Gives a technology of the organization. Needs a key that can read. */
        public Answer<OrganizationTechnology> get(String organization, String technology) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies/{technology}", null), new String[] {organization, technology}, null, null, Options.NONE, OrganizationTechnology.class);
        }

        /** Gives a technology of the organization. Needs a key that can read. */
        public Answer<OrganizationTechnology> get(String organization, String technology, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies/{technology}", null), new String[] {organization, technology}, null, null, options, OrganizationTechnology.class);
        }

        /** Lists the technologies that only the organization has, by name. Needs a key that can read. */
        public Answer<OrganizationTechnologyPage> list(String organization) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies", null), new String[] {organization}, null, null, Options.NONE, OrganizationTechnologyPage.class);
        }

        /** Lists the technologies that only the organization has, by name. Needs a key that can read. */
        public Answer<OrganizationTechnologyPage> list(String organization, TechnologiesListQuery query) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies", null), new String[] {organization}, query, null, Options.NONE, OrganizationTechnologyPage.class);
        }

        /** Lists the technologies that only the organization has, by name. Needs a key that can read. */
        public Answer<OrganizationTechnologyPage> list(String organization, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies", null), new String[] {organization}, null, null, options, OrganizationTechnologyPage.class);
        }

        /** Lists the technologies that only the organization has, by name. Needs a key that can read. */
        public Answer<OrganizationTechnologyPage> list(String organization, TechnologiesListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies", null), new String[] {organization}, query, null, options, OrganizationTechnologyPage.class);
        }

        /** Lists the technologies that only the organization has, by name. Needs a key that can read. */
        public Iterable<OrganizationTechnology> all(String organization) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/technologies", null), new String[] {organization}, null, Options.NONE, OrganizationTechnology.class);
        }

        /** Lists the technologies that only the organization has, by name. Needs a key that can read. */
        public Iterable<OrganizationTechnology> all(String organization, TechnologiesListQuery query) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/technologies", null), new String[] {organization}, query, Options.NONE, OrganizationTechnology.class);
        }

        /** Gives the picture of a technology of the organization. Needs a key that can read. */
        public Answer<byte[]> picture(String organization, String technology) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies/{technology}/picture", null), new String[] {organization, technology}, null, null, Options.NONE, byte[].class);
        }

        /** Gives the picture of a technology of the organization. Needs a key that can read. */
        public Answer<byte[]> picture(String organization, String technology, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies/{technology}/picture", null), new String[] {organization, technology}, null, null, options, byte[].class);
        }

        /** Gives a technology of the organization a picture, which is sent as it is. Needs a key that can look after the organization. */
        public Answer<OrganizationTechnology> setPicture(String organization, String technology, byte[] body) {
            return Api.this.one(new Operation("PUT", "/organizations/{organization}/technologies/{technology}/picture", "image/*"), new String[] {organization, technology}, null, body, Options.NONE, OrganizationTechnology.class);
        }

        /** Gives a technology of the organization a picture, which is sent as it is. Needs a key that can look after the organization. */
        public Answer<OrganizationTechnology> setPicture(String organization, String technology, byte[] body, Options options) {
            return Api.this.one(new Operation("PUT", "/organizations/{organization}/technologies/{technology}/picture", "image/*"), new String[] {organization, technology}, null, body, options, OrganizationTechnology.class);
        }

        /** Changes some fields of a technology. Landscapes that have it keep it as it was. Needs a key that can look after the organization. */
        public Answer<OrganizationTechnology> update(String organization, String technology, OrganizationTechnologyFields body) {
            return Api.this.one(new Operation("PATCH", "/organizations/{organization}/technologies/{technology}", "application/json"), new String[] {organization, technology}, null, body, Options.NONE, OrganizationTechnology.class);
        }

        /** Changes some fields of a technology. Landscapes that have it keep it as it was. Needs a key that can look after the organization. */
        public Answer<OrganizationTechnology> update(String organization, String technology, OrganizationTechnologyFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/organizations/{organization}/technologies/{technology}", "application/json"), new String[] {organization, technology}, null, body, options, OrganizationTechnology.class);
        }
    }

    public final class VersionsApi {

        /** Keeps a version of how things are now. Needs a key that can write. */
        public Answer<VersionInfo> create(String landscape, NewVersion body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/versions", "application/json"), new String[] {landscape}, null, body, Options.NONE, VersionInfo.class);
        }

        /** Keeps a version of how things are now. Needs a key that can write. */
        public Answer<VersionInfo> create(String landscape, NewVersion body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/versions", "application/json"), new String[] {landscape}, null, body, options, VersionInfo.class);
        }

        /** Deletes a version for good. Links that show it end. Needs a key that can look after the organization. */
        public Answer<Void> delete(String landscape, String version) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/versions/{version}", null), new String[] {landscape, version}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a version for good. Links that show it end. Needs a key that can look after the organization. */
        public Answer<Void> delete(String landscape, String version, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/versions/{version}", null), new String[] {landscape, version}, null, null, options, Void.class);
        }

        /** Gives what's noted about a version. Needs a key that can read. */
        public Answer<VersionInfo> get(String landscape, String version) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/versions/{version}", null), new String[] {landscape, version}, null, null, Options.NONE, VersionInfo.class);
        }

        /** Gives what's noted about a version. Needs a key that can read. */
        public Answer<VersionInfo> get(String landscape, String version, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/versions/{version}", null), new String[] {landscape, version}, null, null, options, VersionInfo.class);
        }

        /** Lists versions, the latest first. Needs a key that can read. */
        public Answer<VersionInfoPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/versions", null), new String[] {landscape}, null, null, Options.NONE, VersionInfoPage.class);
        }

        /** Lists versions, the latest first. Needs a key that can read. */
        public Answer<VersionInfoPage> list(String landscape, VersionsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/versions", null), new String[] {landscape}, query, null, Options.NONE, VersionInfoPage.class);
        }

        /** Lists versions, the latest first. Needs a key that can read. */
        public Answer<VersionInfoPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/versions", null), new String[] {landscape}, null, null, options, VersionInfoPage.class);
        }

        /** Lists versions, the latest first. Needs a key that can read. */
        public Answer<VersionInfoPage> list(String landscape, VersionsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/versions", null), new String[] {landscape}, query, null, options, VersionInfoPage.class);
        }

        /** Lists versions, the latest first. Needs a key that can read. */
        public Iterable<VersionInfo> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/versions", null), new String[] {landscape}, null, Options.NONE, VersionInfo.class);
        }

        /** Lists versions, the latest first. Needs a key that can read. */
        public Iterable<VersionInfo> all(String landscape, VersionsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/versions", null), new String[] {landscape}, query, Options.NONE, VersionInfo.class);
        }

        /** Changes the name or the notes of a version. Needs a key that can write. */
        public Answer<VersionInfo> update(String landscape, String version, VersionFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/versions/{version}", "application/json"), new String[] {landscape, version}, null, body, Options.NONE, VersionInfo.class);
        }

        /** Changes the name or the notes of a version. Needs a key that can write. */
        public Answer<VersionInfo> update(String landscape, String version, VersionFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/versions/{version}", "application/json"), new String[] {landscape, version}, null, body, options, VersionInfo.class);
        }
    }

    public final class WebhookEventsApi {

        /** Lists what was sent in the last 30 days, the last first. Needs a key that can look after the organization. */
        public Answer<DeliveryPage> list() {
            return Api.this.one(new Operation("GET", "/webhook-events", null), new String[] {}, null, null, Options.NONE, DeliveryPage.class);
        }

        /** Lists what was sent in the last 30 days, the last first. Needs a key that can look after the organization. */
        public Answer<DeliveryPage> list(WebhookEventsListQuery query) {
            return Api.this.one(new Operation("GET", "/webhook-events", null), new String[] {}, query, null, Options.NONE, DeliveryPage.class);
        }

        /** Lists what was sent in the last 30 days, the last first. Needs a key that can look after the organization. */
        public Answer<DeliveryPage> list(Options options) {
            return Api.this.one(new Operation("GET", "/webhook-events", null), new String[] {}, null, null, options, DeliveryPage.class);
        }

        /** Lists what was sent in the last 30 days, the last first. Needs a key that can look after the organization. */
        public Answer<DeliveryPage> list(WebhookEventsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/webhook-events", null), new String[] {}, query, null, options, DeliveryPage.class);
        }

        /** Lists what was sent in the last 30 days, the last first. Needs a key that can look after the organization. */
        public Iterable<Delivery> all() {
            return Api.this.all(new Operation("GET", "/webhook-events", null), new String[] {}, null, Options.NONE, Delivery.class);
        }

        /** Lists what was sent in the last 30 days, the last first. Needs a key that can look after the organization. */
        public Iterable<Delivery> all(WebhookEventsListQuery query) {
            return Api.this.all(new Operation("GET", "/webhook-events", null), new String[] {}, query, Options.NONE, Delivery.class);
        }

        /** Sends an event again, with the same id. Needs a key that can look after the organization. */
        public Answer<Void> resend(String webhook, String event) {
            return Api.this.one(new Operation("POST", "/webhooks/{webhook}/events/{event}/resend", null), new String[] {webhook, event}, null, null, Options.NONE, Void.class);
        }

        /** Sends an event again, with the same id. Needs a key that can look after the organization. */
        public Answer<Void> resend(String webhook, String event, Options options) {
            return Api.this.one(new Operation("POST", "/webhooks/{webhook}/events/{event}/resend", null), new String[] {webhook, event}, null, null, options, Void.class);
        }

        /** Lists what a webhook can be told of. Needs a key that can look after the organization. */
        public Answer<List<Family>> types() {
            return Api.this.many(new Operation("GET", "/webhook-events/types", null), new String[] {}, null, null, Options.NONE, Family.class);
        }

        /** Lists what a webhook can be told of. Needs a key that can look after the organization. */
        public Answer<List<Family>> types(Options options) {
            return Api.this.many(new Operation("GET", "/webhook-events/types", null), new String[] {}, null, null, options, Family.class);
        }
    }

    public final class WebhooksApi {

        /** Adds a webhook, and gives its secret this once. Needs a key that can look after the organization. */
        public Answer<WithSecret> create(NewHook body) {
            return Api.this.one(new Operation("POST", "/webhooks", "application/json"), new String[] {}, null, body, Options.NONE, WithSecret.class);
        }

        /** Adds a webhook, and gives its secret this once. Needs a key that can look after the organization. */
        public Answer<WithSecret> create(NewHook body, Options options) {
            return Api.this.one(new Operation("POST", "/webhooks", "application/json"), new String[] {}, null, body, options, WithSecret.class);
        }

        /** Deletes a webhook with its history. Needs a key that can look after the organization. */
        public Answer<Void> delete(String webhook) {
            return Api.this.one(new Operation("DELETE", "/webhooks/{webhook}", null), new String[] {webhook}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a webhook with its history. Needs a key that can look after the organization. */
        public Answer<Void> delete(String webhook, Options options) {
            return Api.this.one(new Operation("DELETE", "/webhooks/{webhook}", null), new String[] {webhook}, null, null, options, Void.class);
        }

        /** Gives a webhook. Needs a key that can look after the organization. */
        public Answer<HookInfo> get(String webhook) {
            return Api.this.one(new Operation("GET", "/webhooks/{webhook}", null), new String[] {webhook}, null, null, Options.NONE, HookInfo.class);
        }

        /** Gives a webhook. Needs a key that can look after the organization. */
        public Answer<HookInfo> get(String webhook, Options options) {
            return Api.this.one(new Operation("GET", "/webhooks/{webhook}", null), new String[] {webhook}, null, null, options, HookInfo.class);
        }

        /** Lists the webhooks of the organization by name. Needs a key that can look after the organization. */
        public Answer<HookInfoPage> list() {
            return Api.this.one(new Operation("GET", "/webhooks", null), new String[] {}, null, null, Options.NONE, HookInfoPage.class);
        }

        /** Lists the webhooks of the organization by name. Needs a key that can look after the organization. */
        public Answer<HookInfoPage> list(WebhooksListQuery query) {
            return Api.this.one(new Operation("GET", "/webhooks", null), new String[] {}, query, null, Options.NONE, HookInfoPage.class);
        }

        /** Lists the webhooks of the organization by name. Needs a key that can look after the organization. */
        public Answer<HookInfoPage> list(Options options) {
            return Api.this.one(new Operation("GET", "/webhooks", null), new String[] {}, null, null, options, HookInfoPage.class);
        }

        /** Lists the webhooks of the organization by name. Needs a key that can look after the organization. */
        public Answer<HookInfoPage> list(WebhooksListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/webhooks", null), new String[] {}, query, null, options, HookInfoPage.class);
        }

        /** Lists the webhooks of the organization by name. Needs a key that can look after the organization. */
        public Iterable<HookInfo> all() {
            return Api.this.all(new Operation("GET", "/webhooks", null), new String[] {}, null, Options.NONE, HookInfo.class);
        }

        /** Lists the webhooks of the organization by name. Needs a key that can look after the organization. */
        public Iterable<HookInfo> all(WebhooksListQuery query) {
            return Api.this.all(new Operation("GET", "/webhooks", null), new String[] {}, query, Options.NONE, HookInfo.class);
        }

        /** Gives a webhook another secret. Needs a key that can look after the organization. */
        public Answer<Secret> secret(String webhook, Rotation body) {
            return Api.this.one(new Operation("POST", "/webhooks/{webhook}/secret", "application/json"), new String[] {webhook}, null, body, Options.NONE, Secret.class);
        }

        /** Gives a webhook another secret. Needs a key that can look after the organization. */
        public Answer<Secret> secret(String webhook, Rotation body, Options options) {
            return Api.this.one(new Operation("POST", "/webhooks/{webhook}/secret", "application/json"), new String[] {webhook}, null, body, options, Secret.class);
        }

        /** Sends a test there at once, and tells what came of it. Needs a key that can look after the organization. */
        public Answer<WebhookTest> test(String webhook) {
            return Api.this.one(new Operation("POST", "/webhooks/{webhook}/test", null), new String[] {webhook}, null, null, Options.NONE, WebhookTest.class);
        }

        /** Sends a test there at once, and tells what came of it. Needs a key that can look after the organization. */
        public Answer<WebhookTest> test(String webhook, Options options) {
            return Api.this.one(new Operation("POST", "/webhooks/{webhook}/test", null), new String[] {webhook}, null, null, options, WebhookTest.class);
        }

        /** Changes a webhook, or turns it on or off. Needs a key that can look after the organization. */
        public Answer<HookInfo> update(String webhook, HookFields body) {
            return Api.this.one(new Operation("PATCH", "/webhooks/{webhook}", "application/json"), new String[] {webhook}, null, body, Options.NONE, HookInfo.class);
        }

        /** Changes a webhook, or turns it on or off. Needs a key that can look after the organization. */
        public Answer<HookInfo> update(String webhook, HookFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/webhooks/{webhook}", "application/json"), new String[] {webhook}, null, body, options, HookInfo.class);
        }
    }

    public final class WorkApi {

        /** Says that an agent is still at it. It ends by itself after 30 minutes without. Needs a key that can write. */
        public Answer<Work> beat(String landscape, String session) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/work-sessions/{session}/beat", null), new String[] {landscape, session}, null, null, Options.NONE, Work.class);
        }

        /** Says that an agent is still at it. It ends by itself after 30 minutes without. Needs a key that can write. */
        public Answer<Work> beat(String landscape, String session, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/work-sessions/{session}/beat", null), new String[] {landscape, session}, null, null, options, Work.class);
        }

        /** Says what an agent is about to do and where, and gives it what to know for that. Needs a key that can write. */
        public Answer<WorkBegun> begin(String landscape, NewWork body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/work-sessions", "application/json"), new String[] {landscape}, null, body, Options.NONE, WorkBegun.class);
        }

        /** Says what an agent is about to do and where, and gives it what to know for that. Needs a key that can write. */
        public Answer<WorkBegun> begin(String landscape, NewWork body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/work-sessions", "application/json"), new String[] {landscape}, null, body, options, WorkBegun.class);
        }

        /** Gives what one has to know for a task: objects, owners, decisions, rules, memories and who else works there. It changes nothing. Needs a key that can read. */
        public Answer<TaskBriefing> brief(String landscape, WorkPlan body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/briefing", "application/json"), new String[] {landscape}, null, body, Options.NONE, TaskBriefing.class);
        }

        /** Gives what one has to know for a task: objects, owners, decisions, rules, memories and who else works there. It changes nothing. Needs a key that can read. */
        public Answer<TaskBriefing> brief(String landscape, WorkPlan body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/briefing", "application/json"), new String[] {landscape}, null, body, options, TaskBriefing.class);
        }

        /** Ends a session, with what came of it and what's left to do. Needs a key that can write. */
        public Answer<Work> finish(String landscape, String session, WorkResult body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/work-sessions/{session}/finish", "application/json"), new String[] {landscape, session}, null, body, Options.NONE, Work.class);
        }

        /** Ends a session, with what came of it and what's left to do. Needs a key that can write. */
        public Answer<Work> finish(String landscape, String session, WorkResult body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/work-sessions/{session}/finish", "application/json"), new String[] {landscape, session}, null, body, options, Work.class);
        }

        /** Gives what holds for a file before it's changed: rules, who works there and memories. Needs a key that can read. */
        public Answer<FileGuard> guard(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/guard", null), new String[] {landscape}, null, null, Options.NONE, FileGuard.class);
        }

        /** Gives what holds for a file before it's changed: rules, who works there and memories. Needs a key that can read. */
        public Answer<FileGuard> guard(String landscape, WorkGuardQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/guard", null), new String[] {landscape}, query, null, Options.NONE, FileGuard.class);
        }

        /** Gives what holds for a file before it's changed: rules, who works there and memories. Needs a key that can read. */
        public Answer<FileGuard> guard(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/guard", null), new String[] {landscape}, null, null, options, FileGuard.class);
        }

        /** Gives what holds for a file before it's changed: rules, who works there and memories. Needs a key that can read. */
        public Answer<FileGuard> guard(String landscape, WorkGuardQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/guard", null), new String[] {landscape}, query, null, options, FileGuard.class);
        }

        /** Lists the sessions of agents, the last one first. Needs a key that can read. */
        public Answer<WorkPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/work-sessions", null), new String[] {landscape}, null, null, Options.NONE, WorkPage.class);
        }

        /** Lists the sessions of agents, the last one first. Needs a key that can read. */
        public Answer<WorkPage> list(String landscape, WorkListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/work-sessions", null), new String[] {landscape}, query, null, Options.NONE, WorkPage.class);
        }

        /** Lists the sessions of agents, the last one first. Needs a key that can read. */
        public Answer<WorkPage> list(String landscape, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/work-sessions", null), new String[] {landscape}, null, null, options, WorkPage.class);
        }

        /** Lists the sessions of agents, the last one first. Needs a key that can read. */
        public Answer<WorkPage> list(String landscape, WorkListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/work-sessions", null), new String[] {landscape}, query, null, options, WorkPage.class);
        }

        /** Lists the sessions of agents, the last one first. Needs a key that can read. */
        public Iterable<Work> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/work-sessions", null), new String[] {landscape}, null, Options.NONE, Work.class);
        }

        /** Lists the sessions of agents, the last one first. Needs a key that can read. */
        public Iterable<Work> all(String landscape, WorkListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/work-sessions", null), new String[] {landscape}, query, Options.NONE, Work.class);
        }
    }
}
