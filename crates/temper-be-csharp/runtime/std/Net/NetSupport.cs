using System;
using System.Collections.Generic;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Text;
using System.Threading.Tasks;

namespace TemperLang.Std.Net
{
    public interface INetResponse
    {
        public int Status { get; }
        public string? ContentType { get; }
        public Task<string?> BodyContent { get; }
    }

    public static class NetSupport
    {
        private class NetResponseImpl : INetResponse
        {
            public readonly HttpStatusCode StatusCode;
            public readonly IDictionary<string, IEnumerable<string>> Headers;
            public int Status {
                get {
                    return (int) StatusCode;
                }
            }
            public string? ContentType {
                get {
                    return Headers["content-type"].FirstOrDefault();
                }
            }
            public Task<string?> BodyContent { get; }

            public NetResponseImpl(
                HttpStatusCode statusCode,
                IDictionary<string, IEnumerable<string>> headers,
                Task<string?> bodyContent
            )
            {
                this.StatusCode = statusCode;
                this.Headers = headers;
                this.BodyContent = bodyContent;
            }
        }

        private static readonly HttpClient _httpClient = new HttpClient();
        /// <summary>Resolves to null when there's no response.</summary>
        public static Task<INetResponse?> StdNetSend(
            string url, string method,
            string? requestBody, string? mimeType
        )
        {
            return TemperLang.Core.Async.TrackIo(Send(url, method, requestBody, mimeType));
        }

        private static async Task<INetResponse?> Send(
            string url, string method,
            string? requestBody, string? mimeType
        )
        {
            HttpMethod httpMethod;
            if (method == "GET")
            {
                httpMethod = HttpMethod.Get;
            }
            else if (method == "POST")
            {
                httpMethod = HttpMethod.Post;
            }
            else
            {
                throw new ArgumentException(method);
            }

            using (var request = new HttpRequestMessage())
            {
                request.RequestUri = new Uri(url);
                request.Method = httpMethod;

                if (requestBody != null)
                {
                    request.Content = new StringContent(requestBody, Encoding.UTF8);
                    if (mimeType != null)
                    {
                        request.Content.Headers.ContentType =
                            new System.Net.Http.Headers.MediaTypeHeaderValue(mimeType);
                    }
                }

                HttpResponseMessage response;
                try
                {
                    response = await _httpClient.SendAsync(
                        request,
                        HttpCompletionOption.ResponseHeadersRead
                    );
                }
                catch (HttpRequestException)
                {
                    return null;
                }

                // Extract status and headers
                var statusCode = response.StatusCode;
                var headers = new Dictionary<string, IEnumerable<string>>();
                foreach (var header in response.Headers)
                {
                    headers[header.Key] = header.Value;
                }

                var bodyTask = TemperLang.Core.Async.TrackIo(LoadBodyAsync(response));
                return new NetResponseImpl(statusCode, headers, bodyTask);
            }
        }

        private static async Task<string?> LoadBodyAsync(HttpResponseMessage response)
        {
            try
            {
                var content = response.Content;
                if (content == null)
                {
                    return null;
                }
                return await content.ReadAsStringAsync();
            }
            catch (HttpRequestException)
            {
                return null;
            }
            finally
            {
                response.Dispose();
            }
        }
    }
}
